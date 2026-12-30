use std::path::PathBuf;

use af_archive::{ContentItemId, SourceAccountId, SourceId};
use af_core::{
    ContentItem, ContentItemStatus, ContentMetadata, Rating, RawPayloadRef, SourceMetadata,
    UserMetadata,
};
use af_source_sdk::CoreMetadata;
use jiff::Timestamp;
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::require_change;
use crate::{row, DatabaseError};

/// Position after the last item of a page. Unlike an offset it stays correct
/// and fast when items are added in the meantime.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContentCursor {
    pub published_at: Timestamp,
    pub id: ContentItemId,
}

impl From<&ContentItem> for ContentCursor {
    fn from(item: &ContentItem) -> Self {
        Self {
            published_at: item.published_at,
            id: item.id.clone(),
        }
    }
}

/// Content items and their metadata layers.
pub struct ContentRepository<'c>(pub(crate) &'c Connection);

impl ContentRepository<'_> {
    pub fn insert(&self, item: &ContentItem) -> Result<(), DatabaseError> {
        let source_id: Option<String> = self
            .0
            .prepare_cached("SELECT source_id FROM source_accounts WHERE id = ?1")?
            .query_row([item.source_account_id.as_str()], |r| r.get(0))
            .optional()?;
        let source_id = source_id.ok_or(DatabaseError::NotFound)?;
        self.0
            .prepare_cached(
                "INSERT INTO content_items
                 (id, source_account_id, source_id, external_id, kind, status, published_at, discovered_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            )?
            .execute(params![
                item.id.as_str(),
                item.source_account_id.as_str(),
                source_id,
                item.source_content_id,
                row::to_name(&item.kind)?,
                row::to_name(&item.status)?,
                item.published_at.as_microsecond(),
                item.discovered_at.as_microsecond(),
            ])?;
        Ok(())
    }

    pub fn get(&self, id: &ContentItemId) -> Result<Option<ContentItem>, DatabaseError> {
        Ok(self
            .0
            .prepare_cached("SELECT * FROM content_items WHERE id = ?1")?
            .query_row([id.as_str()], content_item)
            .optional()?)
    }

    pub fn by_external_id(
        &self,
        source: &SourceId,
        external_id: &str,
    ) -> Result<Option<ContentItem>, DatabaseError> {
        Ok(self
            .0
            .prepare_cached(
                "SELECT * FROM content_items WHERE source_id = ?1 AND external_id = ?2",
            )?
            .query_row([source.as_str(), external_id], content_item)
            .optional()?)
    }

    /// Items of one account, newest first, starting after `after`.
    pub fn page(
        &self,
        account: &SourceAccountId,
        after: Option<&ContentCursor>,
        limit: u32,
    ) -> Result<Vec<ContentItem>, DatabaseError> {
        // No id is larger than U+10FFFF, no time later than i64::MAX.
        let (published_at, id) = after.map_or((i64::MAX, "\u{10FFFF}"), |cursor| {
            (cursor.published_at.as_microsecond(), cursor.id.as_str())
        });
        let items = self
            .0
            .prepare_cached(
                "SELECT * FROM content_items
                 WHERE source_account_id = ?1 AND (published_at, id) < (?2, ?3)
                 ORDER BY published_at DESC, id DESC LIMIT ?4",
            )?
            .query_map(
                params![account.as_str(), published_at, id, limit],
                content_item,
            )?
            .collect::<Result<_, _>>()?;
        Ok(items)
    }

    pub fn set_status(
        &self,
        id: &ContentItemId,
        status: ContentItemStatus,
    ) -> Result<(), DatabaseError> {
        require_change(self.0.execute(
            "UPDATE content_items SET status = ?2, search_indexed_at = NULL WHERE id = ?1",
            params![id.as_str(), row::to_name(&status)?],
        )?)
    }

    /// Saves the layers reported by an adapter. Never touches user metadata.
    pub fn save_adapter_metadata(
        &self,
        id: &ContentItemId,
        core: &CoreMetadata,
        source: &SourceMetadata,
        raw_payload: Option<&RawPayloadRef>,
    ) -> Result<(), DatabaseError> {
        self.mark_search_outdated(id)?;
        self.0.execute(
            "INSERT OR REPLACE INTO metadata_core (content_item_id, caption, language)
             VALUES (?1, ?2, ?3)",
            params![id.as_str(), core.caption, core.language],
        )?;
        self.0.execute(
            "INSERT OR REPLACE INTO metadata_source
             (content_item_id, namespace, fields, raw_relative_path, raw_content_hash, raw_size_bytes)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id.as_str(),
                source.namespace.as_str(),
                row::to_json(&source.fields)?,
                raw_payload
                    .map(|raw| row::to_path_text(&raw.relative_path))
                    .transpose()?,
                raw_payload.map(|raw| &raw.content_hash),
                raw_payload.map(|raw| row::to_i64(raw.size_bytes)).transpose()?,
            ],
        )?;
        Ok(())
    }

    pub fn save_user_metadata(
        &self,
        id: &ContentItemId,
        user: &UserMetadata,
    ) -> Result<(), DatabaseError> {
        self.mark_search_outdated(id)?;
        self.0.execute(
            "INSERT OR REPLACE INTO metadata_user (content_item_id, rating, favorite, note)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                id.as_str(),
                user.rating.map(u8::from),
                user.favorite,
                user.note
            ],
        )?;
        self.0.execute(
            "DELETE FROM metadata_user_tags WHERE content_item_id = ?1",
            [id.as_str()],
        )?;
        for tag in &user.tags {
            self.0.execute(
                "INSERT INTO metadata_user_tags (content_item_id, tag) VALUES (?1, ?2)",
                [id.as_str(), tag],
            )?;
        }
        Ok(())
    }

    /// `None` until an adapter has reported metadata for the item.
    pub fn metadata(&self, id: &ContentItemId) -> Result<Option<ContentMetadata>, DatabaseError> {
        let metadata = self
            .0
            .prepare_cached(
                "SELECT c.caption, c.language, s.*, u.rating, u.favorite, u.note
                 FROM metadata_core c
                 JOIN metadata_source s USING (content_item_id)
                 LEFT JOIN metadata_user u USING (content_item_id)
                 WHERE c.content_item_id = ?1",
            )?
            .query_row([id.as_str()], content_metadata)
            .optional()?;
        let Some(mut metadata) = metadata else {
            return Ok(None);
        };
        metadata.user.tags = self
            .0
            .prepare_cached("SELECT tag FROM metadata_user_tags WHERE content_item_id = ?1")?
            .query_map([id.as_str()], |r| r.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(Some(metadata))
    }

    /// Items that are new or have changed since they were last indexed.
    pub fn pending_search_index(&self, limit: u32) -> Result<Vec<ContentItemId>, DatabaseError> {
        let ids = self
            .0
            .prepare_cached(
                "SELECT id FROM content_items WHERE search_indexed_at IS NULL ORDER BY id LIMIT ?1",
            )?
            .query_map([limit], |r| row::id(r, "id"))?
            .collect::<Result<_, _>>()?;
        Ok(ids)
    }

    pub fn mark_search_indexed(
        &self,
        id: &ContentItemId,
        at: Timestamp,
    ) -> Result<(), DatabaseError> {
        require_change(self.0.execute(
            "UPDATE content_items SET search_indexed_at = ?2 WHERE id = ?1",
            params![id.as_str(), at.as_microsecond()],
        )?)
    }

    fn mark_search_outdated(&self, id: &ContentItemId) -> Result<(), DatabaseError> {
        require_change(self.0.execute(
            "UPDATE content_items SET search_indexed_at = NULL WHERE id = ?1",
            [id.as_str()],
        )?)
    }
}

fn content_item(r: &Row<'_>) -> rusqlite::Result<ContentItem> {
    Ok(ContentItem {
        id: row::id(r, "id")?,
        source_account_id: row::id(r, "source_account_id")?,
        source_content_id: r.get("external_id")?,
        kind: row::name(r, "kind")?,
        status: row::name(r, "status")?,
        published_at: row::time(r, "published_at")?,
        discovered_at: row::time(r, "discovered_at")?,
    })
}

/// Everything but the tags, which live in their own table.
fn content_metadata(r: &Row<'_>) -> rusqlite::Result<ContentMetadata> {
    let raw_path: Option<String> = r.get("raw_relative_path")?;
    Ok(ContentMetadata {
        content_item_id: row::id(r, "content_item_id")?,
        core: CoreMetadata {
            caption: r.get("caption")?,
            language: r.get("language")?,
        },
        source: SourceMetadata {
            namespace: row::text(r, "namespace", SourceId::new)?,
            fields: row::json(r, "fields")?,
        },
        raw_payload: raw_path
            .map(|path| {
                Ok::<_, rusqlite::Error>(RawPayloadRef {
                    relative_path: PathBuf::from(path),
                    content_hash: r.get("raw_content_hash")?,
                    size_bytes: row::u64(r, "raw_size_bytes")?,
                })
            })
            .transpose()?,
        user: UserMetadata {
            tags: Default::default(),
            // The CHECK constraint guarantees a valid rating.
            rating: r
                .get::<_, Option<u8>>("rating")?
                .and_then(|rating| Rating::try_from(rating).ok()),
            favorite: r.get::<_, Option<bool>>("favorite")?.unwrap_or(false),
            note: r.get("note")?,
        },
    })
}
