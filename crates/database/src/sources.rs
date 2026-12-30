use af_archive::{SourceAccountId, SourceId};
use af_core::{SourceAccount, SourceDescriptor, UsernameHistoryEntry};
use af_source_sdk::SourceManifest;
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::{row, DatabaseError};

/// Sources and their accounts.
pub struct SourceRepository<'c>(pub(crate) &'c Connection);

impl SourceRepository<'_> {
    /// Adds a source or updates it after an adapter update.
    pub fn save(&self, source: &SourceDescriptor) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO sources (id, display_name, adapter_api_version, adapter_version, capabilities)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT (id) DO UPDATE SET
                 display_name = excluded.display_name,
                 adapter_api_version = excluded.adapter_api_version,
                 adapter_version = excluded.adapter_version,
                 capabilities = excluded.capabilities",
            params![
                source.manifest.id.as_str(),
                source.manifest.display_name,
                source.manifest.adapter_api_version,
                source.manifest.adapter_version,
                row::to_json(&source.capabilities)?,
            ],
        )?;
        Ok(())
    }

    pub fn list(&self) -> Result<Vec<SourceDescriptor>, DatabaseError> {
        let mut statement = self.0.prepare_cached("SELECT * FROM sources ORDER BY id")?;
        let sources = statement
            .query_map([], |r| {
                Ok(SourceDescriptor {
                    manifest: SourceManifest {
                        id: row::text(r, "id", SourceId::new)?,
                        display_name: r.get("display_name")?,
                        adapter_api_version: r.get("adapter_api_version")?,
                        adapter_version: r.get("adapter_version")?,
                    },
                    capabilities: row::json(r, "capabilities")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(sources)
    }

    pub fn insert_account(&self, account: &SourceAccount) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO source_accounts (id, source_id, external_id, created_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                account.id.as_str(),
                account.source_id.as_str(),
                account.source_account_id,
                account.created_at.as_microsecond(),
            ],
        )?;
        for entry in &account.username_history {
            self.record_username(&account.id, entry)?;
        }
        Ok(())
    }

    /// Recording the same observation twice changes nothing.
    pub fn record_username(
        &self,
        account: &SourceAccountId,
        entry: &UsernameHistoryEntry,
    ) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO source_account_usernames (source_account_id, observed_at, username)
             VALUES (?1, ?2, ?3)
             ON CONFLICT DO NOTHING",
            params![
                account.as_str(),
                entry.observed_at.as_microsecond(),
                entry.username
            ],
        )?;
        Ok(())
    }

    pub fn account(&self, id: &SourceAccountId) -> Result<Option<SourceAccount>, DatabaseError> {
        self.find_account(
            "SELECT * FROM source_accounts WHERE id = ?1",
            params![id.as_str()],
        )
    }

    pub fn account_by_external_id(
        &self,
        source: &SourceId,
        external_id: &str,
    ) -> Result<Option<SourceAccount>, DatabaseError> {
        self.find_account(
            "SELECT * FROM source_accounts WHERE source_id = ?1 AND external_id = ?2",
            params![source.as_str(), external_id],
        )
    }

    fn find_account(
        &self,
        sql: &str,
        params: &[&dyn rusqlite::ToSql],
    ) -> Result<Option<SourceAccount>, DatabaseError> {
        let account = self
            .0
            .prepare_cached(sql)?
            .query_row(params, account_without_history)
            .optional()?;
        account
            .map(|account| {
                Ok(SourceAccount {
                    username_history: self.username_history(&account.id)?,
                    ..account
                })
            })
            .transpose()
    }

    fn username_history(
        &self,
        account: &SourceAccountId,
    ) -> Result<Vec<UsernameHistoryEntry>, DatabaseError> {
        let mut statement = self.0.prepare_cached(
            "SELECT username, observed_at FROM source_account_usernames
             WHERE source_account_id = ?1 ORDER BY observed_at, username",
        )?;
        let history = statement
            .query_map([account.as_str()], |r| {
                Ok(UsernameHistoryEntry {
                    username: r.get("username")?,
                    observed_at: row::time(r, "observed_at")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(history)
    }
}

fn account_without_history(r: &Row<'_>) -> rusqlite::Result<SourceAccount> {
    Ok(SourceAccount {
        id: row::id(r, "id")?,
        source_id: row::text(r, "source_id", SourceId::new)?,
        source_account_id: r.get("external_id")?,
        username_history: Vec::new(),
        created_at: row::time(r, "created_at")?,
    })
}
