use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, TransactionBehavior};
use rusqlite_migration::{Migrations, M};

use crate::{
    AuditLog, ContentRepository, DatabaseError, IdentityRepository, MediaRepository,
    RelationshipRepository, SourceRepository, SyncRepository, TaskRepository,
};

const BUSY_TIMEOUT: Duration = Duration::from_secs(5);

/// Forward-only. A released migration is never edited, only followed by a new
/// one. Each runs in a transaction, so a failure leaves the data untouched.
const MIGRATIONS: &[M<'static>] = &[M::up(include_str!("../migrations/0001_initial.sql"))];

/// An open archive database with an up-to-date schema.
pub struct Database {
    connection: Connection,
}

impl Database {
    /// Opens or creates the database, including its folder, and migrates it.
    pub fn open(path: &Path) -> Result<Self, DatabaseError> {
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory).map_err(DatabaseError::Folder)?;
        }
        Self::prepare(Connection::open(path)?)
    }

    /// A temporary database for tests.
    pub fn open_in_memory() -> Result<Self, DatabaseError> {
        Self::prepare(Connection::open_in_memory()?)
    }

    fn prepare(mut connection: Connection) -> Result<Self, DatabaseError> {
        connection.busy_timeout(BUSY_TIMEOUT)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", true)?;
        Migrations::from_slice(MIGRATIONS).to_latest(&mut connection)?;
        Ok(Self { connection })
    }

    pub fn read(&self) -> Repositories<'_> {
        Repositories {
            connection: &self.connection,
        }
    }

    /// Runs `work` in one transaction. Nothing is kept if it returns an error.
    pub fn write<T, E: From<DatabaseError>>(
        &mut self,
        work: impl FnOnce(Repositories<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let transaction = self
            .connection
            .transaction_with_behavior(TransactionBehavior::Immediate)
            .map_err(DatabaseError::from)?;
        let value = work(Repositories {
            connection: &transaction,
        })?;
        transaction.commit().map_err(DatabaseError::from)?;
        Ok(value)
    }
}

/// Access to all repositories on one connection or transaction.
#[derive(Clone, Copy)]
pub struct Repositories<'c> {
    connection: &'c Connection,
}

impl<'c> Repositories<'c> {
    pub fn sources(self) -> SourceRepository<'c> {
        SourceRepository(self.connection)
    }

    pub fn identities(self) -> IdentityRepository<'c> {
        IdentityRepository(self.connection)
    }

    pub fn content(self) -> ContentRepository<'c> {
        ContentRepository(self.connection)
    }

    pub fn media(self) -> MediaRepository<'c> {
        MediaRepository(self.connection)
    }

    pub fn relationships(self) -> RelationshipRepository<'c> {
        RelationshipRepository(self.connection)
    }

    pub fn tasks(self) -> TaskRepository<'c> {
        TaskRepository(self.connection)
    }

    pub fn syncs(self) -> SyncRepository<'c> {
        SyncRepository(self.connection)
    }

    pub fn audit(self) -> AuditLog<'c> {
        AuditLog(self.connection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn migrations_are_valid() {
        Migrations::from_slice(MIGRATIONS).validate().unwrap();
    }

    fn plan(database: &Database, sql: &str) -> String {
        let mut statement = database
            .connection
            .prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
            .unwrap();
        let steps: Vec<String> = statement
            .query_map([], |row| row.get("detail"))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        steps.join("; ")
    }

    #[test]
    fn queries_that_grow_with_the_archive_use_an_index() {
        let database = Database::open_in_memory().unwrap();
        for sql in [
            "SELECT * FROM source_accounts WHERE source_id = 'x' AND external_id = 'y'",
            "SELECT * FROM content_items WHERE source_id = 'x' AND external_id = 'y'",
            "SELECT * FROM content_items WHERE source_account_id = 'x' ORDER BY published_at DESC, id DESC",
            "SELECT * FROM content_items ORDER BY published_at DESC, id DESC",
            "SELECT * FROM content_items WHERE kind = 'x' ORDER BY published_at DESC, id DESC",
            "SELECT id FROM content_items WHERE search_indexed_at IS NULL",
            "SELECT * FROM physical_blobs WHERE content_hash = 'x'",
            "SELECT * FROM media_references WHERE media_asset_id = 'x'",
            "SELECT * FROM tasks WHERE status = 'x'",
            "SELECT * FROM provenance WHERE source_id = 'x' AND content_external_id = 'y'",
        ] {
            let plan = plan(&database, sql);
            assert!(plan.contains("USING"), "{sql}: {plan}");
            assert!(!plan.contains("TEMP B-TREE"), "{sql}: {plan}");
        }
    }
}
