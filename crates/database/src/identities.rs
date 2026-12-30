use af_archive::ArchiveIdentityId;
use af_core::ArchiveIdentity;
use rusqlite::{params, Connection, OptionalExtension};

use crate::{row, DatabaseError};

/// Groupings of accounts made by the user.
pub struct IdentityRepository<'c>(pub(crate) &'c Connection);

impl IdentityRepository<'_> {
    /// Adds an identity or replaces its label and links.
    pub fn save(&self, identity: &ArchiveIdentity) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO archive_identities (id, label, created_at) VALUES (?1, ?2, ?3)
             ON CONFLICT (id) DO UPDATE SET label = excluded.label",
            params![
                identity.id.as_str(),
                identity.label,
                identity.created_at.as_microsecond()
            ],
        )?;
        self.0.execute(
            "DELETE FROM identity_links WHERE archive_identity_id = ?1",
            [identity.id.as_str()],
        )?;
        for account in &identity.linked_source_account_ids {
            self.0.execute(
                "INSERT INTO identity_links (archive_identity_id, source_account_id) VALUES (?1, ?2)",
                [identity.id.as_str(), account.as_str()],
            )?;
        }
        Ok(())
    }

    /// Linked accounts are ordered by id.
    pub fn get(&self, id: &ArchiveIdentityId) -> Result<Option<ArchiveIdentity>, DatabaseError> {
        let identity = self
            .0
            .query_row(
                "SELECT * FROM archive_identities WHERE id = ?1",
                [id.as_str()],
                |r| {
                    Ok(ArchiveIdentity {
                        id: row::id(r, "id")?,
                        label: r.get("label")?,
                        linked_source_account_ids: Vec::new(),
                        created_at: row::time(r, "created_at")?,
                    })
                },
            )
            .optional()?;
        let Some(mut identity) = identity else {
            return Ok(None);
        };
        identity.linked_source_account_ids = self
            .0
            .prepare_cached(
                "SELECT source_account_id FROM identity_links
                 WHERE archive_identity_id = ?1 ORDER BY source_account_id",
            )?
            .query_map([id.as_str()], |r| row::id(r, "source_account_id"))?
            .collect::<Result<_, _>>()?;
        Ok(Some(identity))
    }
}
