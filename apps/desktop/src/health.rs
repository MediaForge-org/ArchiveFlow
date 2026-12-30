//! App self-check. Runs on a worker thread, like all work that may block.

use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::thread;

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
    #[error("app version is missing")]
    MissingVersion,
    #[error("health check stopped unexpectedly")]
    WorkerStopped,
}

pub enum HealthState {
    Checking,
    Healthy(HealthStatus),
    Failed(HealthError),
}

pub struct HealthMonitor {
    state: HealthState,
    result: Receiver<Result<HealthStatus, HealthError>>,
}

impl HealthMonitor {
    /// Starts the check and repaints `ctx` once the result is available.
    pub fn start(ctx: egui::Context) -> Self {
        let (sender, result) = channel();
        thread::spawn(move || {
            // Sending fails only if the monitor was dropped in the meantime.
            let _ = sender.send(check(env!("CARGO_PKG_VERSION")));
            ctx.request_repaint();
        });
        Self {
            state: HealthState::Checking,
            result,
        }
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

fn check(app_version: &str) -> Result<HealthStatus, HealthError> {
    if app_version.trim().is_empty() {
        return Err(HealthError::MissingVersion);
    }
    Ok(HealthStatus {
        app_version: app_version.to_string(),
        build_fingerprint: af_hashing::hash_bytes(app_version.as_bytes()).to_string(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_version_and_fingerprint() {
        let status = check("0.1.0").unwrap();
        assert_eq!(status.app_version, "0.1.0");
        assert_eq!(status.build_fingerprint.len(), 64);
    }

    #[test]
    fn rejects_an_empty_version_with_a_typed_error() {
        assert_eq!(check("  "), Err(HealthError::MissingVersion));
    }

    #[test]
    fn a_stopped_worker_becomes_an_error_instead_of_loading_forever() {
        let (_, result) = channel();
        let mut monitor = HealthMonitor {
            state: HealthState::Checking,
            result,
        };
        assert!(matches!(
            monitor.poll(),
            HealthState::Failed(HealthError::WorkerStopped)
        ));
    }
}
