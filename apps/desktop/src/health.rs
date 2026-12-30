//! App self-check: opens the archive database and registers the installed
//! sources in it. Runs on a worker thread, like all work that may block.

use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

use af_core::{SourceDescriptor, SourceRegistry};
use af_database::{Database, DatabaseError};
use af_diagnostics::{LogEvent, Logger, Subsystem};
use af_source_sdk::SourceAdapter;
use eframe::egui;
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HealthStatus {
    pub app_version: String,
    /// Shows that the shared hashing crate is wired up. Not a real metric.
    pub build_fingerprint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum HealthError {
    #[error("App-Version fehlt")]
    MissingVersion,
    #[error("Die Datenbank stammt von einer neueren ArchiveFlow-Version")]
    NewerDatabase,
    #[error("Die Datenbank konnte nicht geöffnet werden")]
    DatabaseUnavailable,
    #[error("Zustandsprüfung unerwartet beendet")]
    WorkerStopped,
}

impl From<DatabaseError> for HealthError {
    fn from(error: DatabaseError) -> Self {
        match error {
            DatabaseError::NewerSchema => Self::NewerDatabase,
            _ => Self::DatabaseUnavailable,
        }
    }
}

pub enum HealthState {
    Checking,
    Healthy(HealthStatus),
    Failed(HealthError),
}

pub struct HealthMonitor {
    ctx: egui::Context,
    database: PathBuf,
    sources: Vec<SourceDescriptor>,
    logger: Logger,
    state: HealthState,
    result: Receiver<Result<HealthStatus, HealthError>>,
}

impl HealthMonitor {
    /// Starts the check and repaints `ctx` once the result is available.
    pub fn start(
        ctx: egui::Context,
        database: PathBuf,
        sources: &SourceRegistry,
        logger: Logger,
    ) -> Self {
        let sources: Vec<_> = sources
            .iter()
            .map(|adapter| SourceDescriptor::from(adapter.as_ref() as &dyn SourceAdapter))
            .collect();
        let result = spawn_check(&ctx, &database, &sources, &logger);
        Self {
            ctx,
            database,
            sources,
            logger,
            state: HealthState::Checking,
            result,
        }
    }

    pub fn retry(&mut self) {
        self.state = HealthState::Checking;
        self.result = spawn_check(&self.ctx, &self.database, &self.sources, &self.logger);
    }

    pub fn poll(&mut self) -> &HealthState {
        if matches!(self.state, HealthState::Checking) {
            match self.result.try_recv() {
                Ok(Ok(status)) => self.state = HealthState::Healthy(status),
                Ok(Err(error)) => self.state = HealthState::Failed(error),
                Err(TryRecvError::Disconnected) => {
                    self.state = HealthState::Failed(HealthError::WorkerStopped);
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        &self.state
    }
}

fn spawn_check(
    ctx: &egui::Context,
    database: &Path,
    sources: &[SourceDescriptor],
    logger: &Logger,
) -> Receiver<Result<HealthStatus, HealthError>> {
    let (sender, result) = channel();
    let (ctx, database, sources) = (ctx.clone(), database.to_owned(), sources.to_owned());
    let logger = logger.clone();
    thread::spawn(move || {
        // Sending fails only if the monitor was dropped in the meantime.
        let _ = sender.send(check(
            env!("CARGO_PKG_VERSION"),
            &database,
            &sources,
            &logger,
        ));
        ctx.request_repaint();
    });
    result
}

fn check(
    app_version: &str,
    database: &Path,
    sources: &[SourceDescriptor],
    logger: &Logger,
) -> Result<HealthStatus, HealthError> {
    if app_version.trim().is_empty() {
        return Err(HealthError::MissingVersion);
    }
    register_sources(database, sources).inspect_err(|error| {
        logger.log(LogEvent::failure(
            Subsystem::Database,
            "archive database is unavailable",
            error,
        ));
    })?;
    Ok(HealthStatus {
        app_version: app_version.to_string(),
        build_fingerprint: af_hashing::hash_bytes(app_version.as_bytes()).to_string(),
    })
}

fn register_sources(database: &Path, sources: &[SourceDescriptor]) -> Result<(), DatabaseError> {
    Database::open(database)?.write(|db| {
        sources
            .iter()
            .try_for_each(|source| db.sources().save(source))
    })
}

#[cfg(test)]
mod tests {
    use af_source_sdk::testing::DummyAdapter;

    use super::*;

    #[test]
    fn opens_the_database_and_registers_the_sources() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("data/archive.db");
        let source = SourceDescriptor::from(&DummyAdapter::new("dummy") as &dyn SourceAdapter);

        let status = check(
            "0.1.0",
            &path,
            std::slice::from_ref(&source),
            &Logger::disabled(),
        )
        .unwrap();
        assert_eq!(status.app_version, "0.1.0");
        assert_eq!(status.build_fingerprint.len(), 64);
        let database = Database::open(&path).unwrap();
        assert_eq!(database.read().sources().list().unwrap(), [source]);
    }

    #[test]
    fn reports_failures_as_typed_errors() {
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            check(
                "  ",
                &directory.path().join("archive.db"),
                &[],
                &Logger::disabled()
            ),
            Err(HealthError::MissingVersion)
        );
        // A folder is not a database.
        assert_eq!(
            check("0.1.0", directory.path(), &[], &Logger::disabled()),
            Err(HealthError::DatabaseUnavailable)
        );
    }

    #[test]
    fn a_stopped_worker_becomes_an_error_instead_of_loading_forever() {
        let (_, result) = channel();
        let mut monitor = HealthMonitor {
            ctx: egui::Context::default(),
            database: PathBuf::new(),
            sources: Vec::new(),
            logger: Logger::disabled(),
            state: HealthState::Checking,
            result,
        };
        assert!(matches!(
            monitor.poll(),
            HealthState::Failed(HealthError::WorkerStopped)
        ));
    }
}
