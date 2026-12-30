use af_archive::ArchiveFlowId;
use jiff::Timestamp;
use rusqlite::{params, Connection};
use serde_json::Value;

use crate::{row, DatabaseError};

/// Something that happened to the archive. `detail` must not contain
/// credentials or cookies.
#[derive(Debug, Clone, PartialEq)]
pub struct AuditEvent {
    pub occurred_at: Timestamp,
    /// Stable, machine-readable name such as `blob.moved`.
    pub action: String,
    pub entity_id: Option<ArchiveFlowId>,
    pub detail: Value,
}

/// Append-only log.
pub struct AuditLog<'c>(pub(crate) &'c Connection);

impl AuditLog<'_> {
    pub fn append(&self, event: &AuditEvent) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO audit_events (occurred_at, action, entity_id, detail)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                event.occurred_at.as_microsecond(),
                event.action,
                event.entity_id.as_ref().map(ArchiveFlowId::as_str),
                row::to_json(&event.detail)?,
            ],
        )?;
        Ok(())
    }

    /// The latest events of an entity, newest first.
    pub fn recent(
        &self,
        entity: &ArchiveFlowId,
        limit: u32,
    ) -> Result<Vec<AuditEvent>, DatabaseError> {
        let events = self
            .0
            .prepare_cached(
                "SELECT * FROM audit_events WHERE entity_id = ?1 ORDER BY id DESC LIMIT ?2",
            )?
            .query_map(params![entity.as_str(), limit], |r| {
                Ok(AuditEvent {
                    occurred_at: row::time(r, "occurred_at")?,
                    action: r.get("action")?,
                    entity_id: row::opt_text(r, "entity_id", ArchiveFlowId::try_from)?,
                    detail: row::json(r, "detail")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(events)
    }
}
