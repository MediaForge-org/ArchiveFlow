use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::Arc;
use std::thread;

use crate::rotation::{log_files, RotatingFile};
use crate::{LogEvent, Redactor, Severity};

#[derive(Debug, Clone)]
pub struct LogConfig {
    pub path: PathBuf,
    /// Size at which a file is rotated.
    pub max_bytes: u64,
    /// Number of files including the current one, at least 1.
    pub max_files: u32,
    pub min_severity: Severity,
    pub redact_paths: bool,
}

impl LogConfig {
    pub fn new(path: PathBuf) -> Self {
        Self {
            path,
            max_bytes: 5 * 1024 * 1024,
            max_files: 5,
            min_severity: Severity::Info,
            redact_paths: true,
        }
    }

    /// All log files, newest first. Some may not exist yet.
    pub fn files(&self) -> Vec<PathBuf> {
        log_files(&self.path, self.max_files)
    }
}

enum Command {
    Write(Box<LogEvent>),
    Flush(Sender<()>),
}

/// Cheap to clone. Events are redacted and written on a background thread,
/// so logging is allowed on the UI thread.
#[derive(Clone)]
pub struct Logger {
    /// `None` for a logger that discards everything.
    commands: Option<Sender<Command>>,
    min_severity: Severity,
    redact_paths: Arc<AtomicBool>,
}

impl Logger {
    pub fn start(config: LogConfig) -> io::Result<Self> {
        let mut file = RotatingFile::open(config.path, config.max_bytes, config.max_files.max(1))?;
        let redact_paths = Arc::new(AtomicBool::new(config.redact_paths));
        let (commands, received) = channel();
        let redact = Arc::clone(&redact_paths);
        thread::Builder::new()
            .name("log-writer".to_string())
            .spawn(move || {
                for command in received {
                    match command {
                        Command::Write(event) => {
                            let redactor = Redactor {
                                redact_paths: redact.load(Ordering::Relaxed),
                            };
                            // A full disk must not take the app down.
                            if let Ok(line) = serde_json::to_string(&redactor.redact(*event)) {
                                let _ = file.write_line(&line);
                            }
                        }
                        Command::Flush(done) => {
                            let _ = done.send(());
                        }
                    }
                }
            })?;
        Ok(Self {
            commands: Some(commands),
            min_severity: config.min_severity,
            redact_paths,
        })
    }

    /// Discards everything, for tests and when no log file can be opened.
    pub fn disabled() -> Self {
        Self {
            commands: None,
            min_severity: Severity::Error,
            redact_paths: Arc::new(AtomicBool::new(true)),
        }
    }

    pub fn log(&self, event: LogEvent) {
        if event.severity < self.min_severity {
            return;
        }
        if let Some(commands) = &self.commands {
            // Fails only if the writer thread is gone.
            let _ = commands.send(Command::Write(Box::new(event)));
        }
    }

    /// Applies to all clones and to events written from now on.
    pub fn set_redact_paths(&self, redact_paths: bool) {
        self.redact_paths.store(redact_paths, Ordering::Relaxed);
    }

    /// Blocks until everything logged so far is written.
    pub fn flush(&self) {
        let (done, finished) = channel();
        if let Some(commands) = &self.commands {
            if commands.send(Command::Flush(done)).is_ok() {
                let _ = finished.recv();
            }
        }
    }
}
