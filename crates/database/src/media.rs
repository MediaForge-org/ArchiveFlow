use std::path::{Path, PathBuf};

use af_archive::{ContentItemId, MediaAssetId, MediaReferenceId, PhysicalBlobId, SourceId};
use af_core::{DownloadProvenance, Provenance};
use af_media_model::{ArchiveLocation, MediaAsset, MediaReference, MediaSequence, PhysicalBlob};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::require_change;
use crate::{row, DatabaseError};

/// Media from the reference in a content item down to the stored files.
pub struct MediaRepository<'c>(pub(crate) &'c Connection);

impl MediaRepository<'_> {
    pub fn insert_blob(&self, blob: &PhysicalBlob) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO physical_blobs (id, content_hash, size_bytes, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                blob.id.as_str(),
                blob.content_hash,
                row::to_i64(blob.size_bytes)?,
                blob.created_at.as_microsecond(),
            ],
        )?;
        Ok(())
    }

    /// Finds already stored bytes, so that they are not stored twice.
    pub fn blob_by_hash(&self, content_hash: &str) -> Result<Option<PhysicalBlob>, DatabaseError> {
        Ok(self
            .0
            .prepare_cached("SELECT * FROM physical_blobs WHERE content_hash = ?1")?
            .query_row([content_hash], |r| {
                Ok(PhysicalBlob {
                    id: row::id(r, "id")?,
                    content_hash: r.get("content_hash")?,
                    size_bytes: row::u64(r, "size_bytes")?,
                    created_at: row::time(r, "created_at")?,
                })
            })
            .optional()?)
    }

    /// Adds a location or updates the state of an existing one. Fails with
    /// `Conflict` if the path already belongs to another blob.
    pub fn save_location(&self, location: &ArchiveLocation) -> Result<(), DatabaseError> {
        let path = row::to_path_text(&location.relative_path)?;
        let changed = self.0.execute(
            "UPDATE blob_locations SET status = ?4, last_verified_at = ?5
             WHERE storage_root = ?1 AND relative_path = ?2 AND physical_blob_id = ?3",
            params![
                location.storage_root,
                path,
                location.physical_blob_id.as_str(),
                row::to_name(&location.status)?,
                location.last_verified_at.map(|time| time.as_microsecond()),
            ],
        )?;
        if changed == 0 {
            self.0.execute(
                "INSERT INTO blob_locations
                 (storage_root, relative_path, physical_blob_id, status, last_verified_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    location.storage_root,
                    path,
                    location.physical_blob_id.as_str(),
                    row::to_name(&location.status)?,
                    location.last_verified_at.map(|time| time.as_microsecond()),
                ],
            )?;
        }
        Ok(())
    }

    /// Records that a file was moved. Blob, asset and content keep their ids.
    pub fn move_location(
        &self,
        from: (&str, &Path),
        to: (&str, &Path),
    ) -> Result<(), DatabaseError> {
        require_change(self.0.execute(
            "UPDATE blob_locations SET storage_root = ?3, relative_path = ?4
             WHERE storage_root = ?1 AND relative_path = ?2",
            params![
                from.0,
                row::to_path_text(from.1)?,
                to.0,
                row::to_path_text(to.1)?
            ],
        )?)
    }

    pub fn locations(&self, blob: &PhysicalBlobId) -> Result<Vec<ArchiveLocation>, DatabaseError> {
        let locations = self
            .0
            .prepare_cached(
                "SELECT * FROM blob_locations WHERE physical_blob_id = ?1
                 ORDER BY storage_root, relative_path",
            )?
            .query_map([blob.as_str()], |r| {
                Ok(ArchiveLocation {
                    physical_blob_id: row::id(r, "physical_blob_id")?,
                    storage_root: r.get("storage_root")?,
                    relative_path: PathBuf::from(r.get::<_, String>("relative_path")?),
                    status: row::name(r, "status")?,
                    last_verified_at: row::opt_time(r, "last_verified_at")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(locations)
    }

    pub fn insert_asset(&self, asset: &MediaAsset) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO media_assets
             (id, kind, width_px, height_px, duration_ms, physical_blob_id, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                asset.id.as_str(),
                row::to_name(&asset.kind)?,
                asset.width_px,
                asset.height_px,
                asset.duration_ms.map(row::to_i64).transpose()?,
                asset.physical_blob_id.as_ref().map(PhysicalBlobId::as_str),
                asset.created_at.as_microsecond(),
            ],
        )?;
        Ok(())
    }

    /// Records that the bytes of an asset are now stored in `blob`.
    pub fn attach_blob(
        &self,
        asset: &MediaAssetId,
        blob: &PhysicalBlobId,
    ) -> Result<(), DatabaseError> {
        require_change(self.0.execute(
            "UPDATE media_assets SET physical_blob_id = ?2 WHERE id = ?1",
            [asset.as_str(), blob.as_str()],
        )?)
    }

    pub fn asset(&self, id: &MediaAssetId) -> Result<Option<MediaAsset>, DatabaseError> {
        Ok(self
            .0
            .prepare_cached("SELECT * FROM media_assets WHERE id = ?1")?
            .query_row([id.as_str()], |r| {
                Ok(MediaAsset {
                    id: row::id(r, "id")?,
                    kind: row::name(r, "kind")?,
                    width_px: r.get("width_px")?,
                    height_px: r.get("height_px")?,
                    duration_ms: row::opt_u64(r, "duration_ms")?,
                    physical_blob_id: row::opt_id(r, "physical_blob_id")?,
                    created_at: row::time(r, "created_at")?,
                })
            })
            .optional()?)
    }

    pub fn insert_sequence(&self, sequence: &MediaSequence) -> Result<(), DatabaseError> {
        let mut statement = self.0.prepare_cached(
            "INSERT INTO media_references
             (id, content_item_id, media_asset_id, external_id, role, position)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for reference in sequence.references() {
            statement.execute(params![
                reference.id.as_str(),
                reference.content_item_id.as_str(),
                reference.media_asset_id.as_str(),
                reference.source_media_id,
                row::to_name(&reference.role)?,
                reference.order,
            ])?;
        }
        Ok(())
    }

    /// The media of a content item in order. Empty before they are resolved.
    pub fn references(&self, item: &ContentItemId) -> Result<Vec<MediaReference>, DatabaseError> {
        let references = self
            .0
            .prepare_cached(
                "SELECT * FROM media_references WHERE content_item_id = ?1 ORDER BY position",
            )?
            .query_map([item.as_str()], |r| {
                Ok(MediaReference {
                    id: row::id(r, "id")?,
                    content_item_id: row::id(r, "content_item_id")?,
                    media_asset_id: row::id(r, "media_asset_id")?,
                    source_media_id: r.get("external_id")?,
                    role: row::name(r, "role")?,
                    order: r.get("position")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(references)
    }

    /// Adds provenance or completes it after the download.
    pub fn save_provenance(&self, provenance: &Provenance) -> Result<(), DatabaseError> {
        let download = provenance.download.as_ref();
        self.0.execute(
            "INSERT OR REPLACE INTO provenance
             (media_reference_id, source_id, account_external_id, content_external_id,
              media_external_id, adapter_version, published_at, discovered_at,
              downloaded_at, candidate, physical_blob_id, content_hash)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                provenance.media_reference_id.as_str(),
                provenance.source_id.as_str(),
                provenance.source_account_id,
                provenance.source_content_id,
                provenance.source_media_id,
                provenance.adapter_version,
                provenance.published_at.as_microsecond(),
                provenance.discovered_at.as_microsecond(),
                download.map(|download| download.downloaded_at.as_microsecond()),
                download
                    .map(|download| row::to_json(&download.candidate))
                    .transpose()?,
                download.map(|download| download.physical_blob_id.as_str()),
                download.map(|download| &download.content_hash),
            ],
        )?;
        Ok(())
    }

    pub fn provenance(
        &self,
        reference: &MediaReferenceId,
    ) -> Result<Option<Provenance>, DatabaseError> {
        Ok(self
            .0
            .prepare_cached("SELECT * FROM provenance WHERE media_reference_id = ?1")?
            .query_row([reference.as_str()], provenance)
            .optional()?)
    }
}

fn provenance(r: &Row<'_>) -> rusqlite::Result<Provenance> {
    let downloaded_at = row::opt_time(r, "downloaded_at")?;
    Ok(Provenance {
        media_reference_id: row::id(r, "media_reference_id")?,
        source_id: row::text(r, "source_id", SourceId::new)?,
        source_account_id: r.get("account_external_id")?,
        source_content_id: r.get("content_external_id")?,
        source_media_id: r.get("media_external_id")?,
        adapter_version: r.get("adapter_version")?,
        published_at: row::time(r, "published_at")?,
        discovered_at: row::time(r, "discovered_at")?,
        download: downloaded_at
            .map(|downloaded_at| {
                Ok::<_, rusqlite::Error>(DownloadProvenance {
                    downloaded_at,
                    candidate: row::json(r, "candidate")?,
                    physical_blob_id: row::id(r, "physical_blob_id")?,
                    content_hash: r.get("content_hash")?,
                })
            })
            .transpose()?,
    })
}
