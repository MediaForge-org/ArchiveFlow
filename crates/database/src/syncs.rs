use af_archive::SourceAccountId;
use af_core::SyncRun;
use rusqlite::{params, Connection};

use crate::{row, DatabaseError};

/// History of sync runs.
pub struct SyncRepository<'c>(pub(crate) &'c Connection);

impl SyncRepository<'_> {
    /// Adds a run or updates its progress and result.
    pub fn save(&self, run: &SyncRun) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO sync_runs
             (id, source_account_id, status, started_at, finished_at,
              new_count, changed_count, missing_remote_count)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (id) DO UPDATE SET
                 status = excluded.status,
                 finished_at = excluded.finished_at,
                 new_count = excluded.new_count,
                 changed_count = excluded.changed_count,
                 missing_remote_count = excluded.missing_remote_count",
            params![
                run.id.as_str(),
                run.source_account_id.as_str(),
                row::to_name(&run.status)?,
                run.started_at.as_microsecond(),
                run.finished_at.map(|time| time.as_microsecond()),
                run.new_count,
                run.changed_count,
                run.missing_remote_count,
            ],
        )?;
        Ok(())
    }

    /// The latest runs of an account, newest first.
    pub fn recent(
        &self,
        account: &SourceAccountId,
        limit: u32,
    ) -> Result<Vec<SyncRun>, DatabaseError> {
        let runs = self
            .0
            .prepare_cached(
                "SELECT * FROM sync_runs WHERE source_account_id = ?1
                 ORDER BY started_at DESC LIMIT ?2",
            )?
            .query_map(params![account.as_str(), limit], |r| {
                Ok(SyncRun {
                    id: row::id(r, "id")?,
                    source_account_id: row::id(r, "source_account_id")?,
                    status: row::name(r, "status")?,
                    started_at: row::time(r, "started_at")?,
                    finished_at: row::opt_time(r, "finished_at")?,
                    new_count: r.get("new_count")?,
                    changed_count: r.get("changed_count")?,
                    missing_remote_count: r.get("missing_remote_count")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(runs)
    }
}
