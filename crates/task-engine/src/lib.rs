//! Source-neutral task engine primitives.
//!
//! Download is just one `TaskKind`. Nothing in this crate may branch on a
//! specific source (Architecture Guardrail: "Generische Task Engine"). The
//! persistent queue and crash recovery land in a later package.

mod graph;
mod job;

pub use graph::{ready_tasks, TaskGraphError};
pub use job::{TaskDependency, TaskJob, TaskKind, TaskStatus};
