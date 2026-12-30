use rusqlite::ffi;
use thiserror::Error;

/// Stable failure kinds. Callers match on the variant, never on SQLite codes
/// or message text.
#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("an entry with the same identity already exists")]
    Conflict(#[source] rusqlite::Error),
    #[error("a referenced entry does not exist or is still in use")]
    BrokenReference(#[source] rusqlite::Error),
    #[error("the entry does not exist")]
    NotFound,
    #[error("the value does not fit into the database")]
    InvalidValue,
    #[error("the database contains data this version cannot read")]
    Corrupt(#[source] rusqlite::Error),
    #[error("the database was created by a newer version of ArchiveFlow")]
    NewerSchema,
    #[error("the database could not be migrated")]
    Migration(#[source] rusqlite_migration::Error),
    #[error("database access failed")]
    Sqlite(#[source] rusqlite::Error),
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(error: rusqlite::Error) -> Self {
        match &error {
            rusqlite::Error::QueryReturnedNoRows => Self::NotFound,
            rusqlite::Error::FromSqlConversionFailure(..)
            | rusqlite::Error::InvalidColumnType(..)
            | rusqlite::Error::IntegralValueOutOfRange(..) => Self::Corrupt(error),
            rusqlite::Error::SqliteFailure(failure, _) => match failure.extended_code {
                ffi::SQLITE_CONSTRAINT_UNIQUE | ffi::SQLITE_CONSTRAINT_PRIMARYKEY => {
                    Self::Conflict(error)
                }
                ffi::SQLITE_CONSTRAINT_FOREIGNKEY => Self::BrokenReference(error),
                _ => Self::Sqlite(error),
            },
            _ => Self::Sqlite(error),
        }
    }
}

impl From<rusqlite_migration::Error> for DatabaseError {
    fn from(error: rusqlite_migration::Error) -> Self {
        match error {
            rusqlite_migration::Error::MigrationDefinition(
                rusqlite_migration::MigrationDefinitionError::DatabaseTooFarAhead,
            ) => Self::NewerSchema,
            other => Self::Migration(other),
        }
    }
}

/// Turns "no row was changed" into `NotFound`.
pub(crate) fn require_change(changed_rows: usize) -> Result<(), DatabaseError> {
    if changed_rows == 0 {
        Err(DatabaseError::NotFound)
    } else {
        Ok(())
    }
}
