use af_archive::TaskJobId;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::{Classify, ErrorClass};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Debug,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Subsystem {
    App,
    Settings,
    Database,
    Storage,
    Tasks,
    Source,
    Companion,
}

/// One line of the log file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LogEvent {
    pub at: Timestamp,
    pub severity: Severity,
    pub subsystem: Subsystem,
    pub message: String,
    /// The job that caused the event, also for work done on its behalf.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<TaskJobId>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub adapter_version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_class: Option<ErrorClass>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_code: Option<String>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub fields: Map<String, Value>,
}

impl LogEvent {
    pub fn new(severity: Severity, subsystem: Subsystem, message: impl Into<String>) -> Self {
        Self {
            at: Timestamp::now(),
            severity,
            subsystem,
            message: message.into(),
            correlation_id: None,
            adapter_version: None,
            error_class: None,
            error_code: None,
            fields: Map::new(),
        }
    }

    /// An error event with the class and code of `error`.
    pub fn failure(
        subsystem: Subsystem,
        message: impl Into<String>,
        error: &(impl Classify + ?Sized),
    ) -> Self {
        Self {
            error_class: Some(error.class()),
            error_code: Some(error.code().to_string()),
            ..Self::new(Severity::Error, subsystem, message)
        }
    }

    pub fn for_task(self, task: TaskJobId) -> Self {
        Self {
            correlation_id: Some(task),
            ..self
        }
    }

    pub fn with_adapter_version(self, version: impl Into<String>) -> Self {
        Self {
            adapter_version: Some(version.into()),
            ..self
        }
    }

    pub fn with_field(mut self, name: impl Into<String>, value: impl Into<Value>) -> Self {
        self.fields.insert(name.into(), value.into());
        self
    }
}
