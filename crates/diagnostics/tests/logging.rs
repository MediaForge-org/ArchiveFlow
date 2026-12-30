use std::fs;
use std::path::Path;

use af_archive::TaskJobId;
use af_diagnostics::{
    write_bundle, BundleInfo, Classify, ErrorClass, LogConfig, LogEvent, Logger, Severity,
    Subsystem,
};

struct DiskFull;

impl Classify for DiskFull {
    fn class(&self) -> ErrorClass {
        ErrorClass::FileSystem
    }

    fn code(&self) -> &'static str {
        "disk_full"
    }
}

fn events(path: &Path) -> Vec<LogEvent> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

fn info(message: impl Into<String>) -> LogEvent {
    LogEvent::new(Severity::Info, Subsystem::App, message)
}

#[test]
fn a_failure_can_be_traced_to_its_task() {
    let directory = tempfile::tempdir().unwrap();
    let config = LogConfig::new(directory.path().join("logs/app.log"));
    let logger = Logger::start(config.clone()).unwrap();
    let task = TaskJobId::new("t1").unwrap();
    let event = LogEvent::failure(Subsystem::Storage, "write failed", &DiskFull)
        .for_task(task.clone())
        .with_adapter_version("1.2.3");
    logger.log(event.clone());
    logger.log(LogEvent::new(
        Severity::Debug,
        Subsystem::App,
        "too detailed",
    ));
    logger.flush();

    let written = events(&config.path);
    assert_eq!(written, [event]);
    assert_eq!(written[0].correlation_id, Some(task));
    assert_eq!(written[0].error_class, Some(ErrorClass::FileSystem));
    assert_eq!(written[0].error_code.as_deref(), Some("disk_full"));
}

#[test]
fn session_cookies_never_reach_the_disk() {
    let directory = tempfile::tempdir().unwrap();
    let config = LogConfig::new(directory.path().join("app.log"));
    let logger = Logger::start(config.clone()).unwrap();
    logger.log(info("Cookie: sessionid=HIDDEN").with_field("cookies", "HIDDEN"));
    logger.flush();
    let content = fs::read_to_string(&config.path).unwrap();
    assert!(!content.contains("HIDDEN"), "{content}");
}

#[test]
fn path_redaction_can_be_changed_while_running() {
    let directory = tempfile::tempdir().unwrap();
    let config = LogConfig::new(directory.path().join("app.log"));
    let logger = Logger::start(config.clone()).unwrap();
    logger.log(info("open /home/someone/a.jpg"));
    logger.flush();
    logger.clone().set_redact_paths(false);
    logger.log(info("open /home/someone/a.jpg"));
    logger.flush();
    let messages: Vec<_> = events(&config.path)
        .into_iter()
        .map(|event| event.message)
        .collect();
    assert_eq!(messages, ["open [path]", "open /home/someone/a.jpg"]);
}

#[test]
fn logs_stay_within_their_limit_across_restarts() {
    let directory = tempfile::tempdir().unwrap();
    let config = LogConfig {
        max_bytes: 1_000,
        max_files: 3,
        ..LogConfig::new(directory.path().join("app.log"))
    };
    for run in 0..3 {
        let logger = Logger::start(config.clone()).unwrap();
        for number in 0..50 {
            logger.log(info(format!("run {run} event {number}")));
        }
        logger.flush();
    }

    let files = fs::read_dir(directory.path()).unwrap().count();
    assert_eq!(files, 3);
    for path in config.files() {
        assert!(fs::metadata(&path).unwrap().len() <= 1_000);
    }
    let newest = events(&config.path);
    assert_eq!(newest.last().unwrap().message, "run 2 event 49");
}

#[test]
fn a_bundle_lists_all_events_in_order_without_private_data() {
    let directory = tempfile::tempdir().unwrap();
    let config = LogConfig {
        max_bytes: 400,
        redact_paths: false,
        ..LogConfig::new(directory.path().join("app.log"))
    };
    let logger = Logger::start(config.clone()).unwrap();
    for number in 0..6 {
        logger.log(info(format!("{number} in /home/HIDDEN/archive")));
    }
    logger.flush();
    // A line cut off by a crash must not break the export.
    let mut damaged = fs::read_to_string(&config.path).unwrap();
    damaged.push_str("{\"at\":");
    fs::write(&config.path, damaged).unwrap();

    let target = directory.path().join("export/bundle.jsonl");
    write_bundle(&target, &BundleInfo::new("0.1.0"), &config.files()).unwrap();
    let bundle = fs::read_to_string(&target).unwrap();
    assert!(!bundle.contains("HIDDEN"), "{bundle}");
    let mut lines = bundle.lines();
    assert!(lines.next().unwrap().contains("\"app_version\":\"0.1.0\""));
    let numbers: Vec<_> = lines
        .map(|line| serde_json::from_str::<LogEvent>(line).unwrap().message)
        .map(|message| message.split(' ').next().unwrap().to_string())
        .collect();
    assert_eq!(numbers, ["0", "1", "2", "3", "4", "5"]);
}

#[test]
fn a_disabled_logger_accepts_events() {
    let logger = Logger::disabled();
    logger.log(info("nobody reads this"));
    logger.flush();
}
