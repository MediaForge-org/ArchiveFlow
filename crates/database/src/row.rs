//! Conversions between domain types and columns.

use std::error::Error;

use af_archive::ArchiveFlowId;
use jiff::Timestamp;
use rusqlite::types::Type;
use rusqlite::Row;
use serde::{de::DeserializeOwned, Serialize};

use crate::DatabaseError;

fn invalid(
    row: &Row<'_>,
    column: &str,
    column_type: Type,
    error: impl Error + Send + Sync + 'static,
) -> rusqlite::Error {
    match row.as_ref().column_index(column) {
        Ok(index) => rusqlite::Error::FromSqlConversionFailure(index, column_type, Box::new(error)),
        Err(missing_column) => missing_column,
    }
}

/// Reads an optional text column through a validating conversion.
pub fn opt_text<T, E>(
    row: &Row<'_>,
    column: &str,
    convert: impl FnOnce(String) -> Result<T, E>,
) -> rusqlite::Result<Option<T>>
where
    E: Error + Send + Sync + 'static,
{
    row.get::<_, Option<String>>(column)?
        .map(|text| convert(text).map_err(|error| invalid(row, column, Type::Text, error)))
        .transpose()
}

pub fn text<T, E>(
    row: &Row<'_>,
    column: &str,
    convert: impl FnOnce(String) -> Result<T, E>,
) -> rusqlite::Result<T>
where
    E: Error + Send + Sync + 'static,
{
    convert(row.get(column)?).map_err(|error| invalid(row, column, Type::Text, error))
}

/// Reads an `af_*` id and checks that it has the expected entity kind.
pub fn id<T>(row: &Row<'_>, column: &str) -> rusqlite::Result<T>
where
    T: TryFrom<ArchiveFlowId, Error = af_archive::ArchiveFlowIdError>,
{
    text(row, column, |raw| ArchiveFlowId::parse(&raw)?.try_into())
}

pub fn opt_id<T>(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<T>>
where
    T: TryFrom<ArchiveFlowId, Error = af_archive::ArchiveFlowIdError>,
{
    opt_text(row, column, |raw| ArchiveFlowId::parse(&raw)?.try_into())
}

pub fn json<T: DeserializeOwned>(row: &Row<'_>, column: &str) -> rusqlite::Result<T> {
    text(row, column, |raw| serde_json::from_str(&raw))
}

pub fn to_json(value: &impl Serialize) -> Result<String, DatabaseError> {
    serde_json::to_string(value).map_err(|_| DatabaseError::InvalidValue)
}

/// Reads a unit enum stored under its serde name.
pub fn name<T: DeserializeOwned>(row: &Row<'_>, column: &str) -> rusqlite::Result<T> {
    text(row, column, |raw| {
        serde_json::from_value(serde_json::Value::String(raw))
    })
}

/// The serde name of a unit enum, so that database, JSON and code agree.
pub fn to_name(value: &impl Serialize) -> Result<String, DatabaseError> {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(name)) => Ok(name),
        _ => Err(DatabaseError::InvalidValue),
    }
}

pub fn opt_time(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<Timestamp>> {
    row.get::<_, Option<i64>>(column)?
        .map(|micros| {
            Timestamp::from_microsecond(micros)
                .map_err(|error| invalid(row, column, Type::Integer, error))
        })
        .transpose()
}

pub fn time(row: &Row<'_>, column: &str) -> rusqlite::Result<Timestamp> {
    let micros = row.get(column)?;
    Timestamp::from_microsecond(micros).map_err(|error| invalid(row, column, Type::Integer, error))
}

/// SQLite integers are signed.
pub fn opt_u64(row: &Row<'_>, column: &str) -> rusqlite::Result<Option<u64>> {
    row.get::<_, Option<i64>>(column)?
        .map(|value| {
            u64::try_from(value).map_err(|error| invalid(row, column, Type::Integer, error))
        })
        .transpose()
}

pub fn u64(row: &Row<'_>, column: &str) -> rusqlite::Result<u64> {
    let value: i64 = row.get(column)?;
    u64::try_from(value).map_err(|error| invalid(row, column, Type::Integer, error))
}

pub fn to_i64(value: u64) -> Result<i64, DatabaseError> {
    i64::try_from(value).map_err(|_| DatabaseError::InvalidValue)
}

/// Paths are stored as text with `/`, so that an archive can move between
/// operating systems.
pub fn to_path_text(path: &std::path::Path) -> Result<String, DatabaseError> {
    let parts: Option<Vec<_>> = path
        .components()
        .map(|component| match component {
            std::path::Component::Normal(part) => part.to_str(),
            _ => None,
        })
        .collect();
    parts
        .filter(|parts| !parts.is_empty())
        .map(|parts| parts.join("/"))
        .ok_or(DatabaseError::InvalidValue)
}
