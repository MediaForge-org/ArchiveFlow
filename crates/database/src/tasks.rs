use af_archive::TaskJobId;
use af_task_engine::{TaskDependency, TaskJob, TaskStatus};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::require_change;
use crate::{row, DatabaseError};

/// Persistent tasks and their dependencies.
pub struct TaskRepository<'c>(pub(crate) &'c Connection);

impl TaskRepository<'_> {
    pub fn insert(&self, job: &TaskJob) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO tasks (id, kind, status) VALUES (?1, ?2, ?3)",
            params![
                job.id.as_str(),
                row::to_name(&job.kind)?,
                row::to_name(&job.status)?
            ],
        )?;
        Ok(())
    }

    /// Both tasks must exist. Cycles are detected by `ready_tasks`.
    pub fn add_dependency(&self, dependency: &TaskDependency) -> Result<(), DatabaseError> {
        self.0.execute(
            "INSERT INTO task_dependencies (task_id, depends_on) VALUES (?1, ?2)",
            [dependency.task_id.as_str(), dependency.depends_on.as_str()],
        )?;
        Ok(())
    }

    pub fn set_status(&self, id: &TaskJobId, status: TaskStatus) -> Result<(), DatabaseError> {
        require_change(self.0.execute(
            "UPDATE tasks SET status = ?2 WHERE id = ?1",
            params![id.as_str(), row::to_name(&status)?],
        )?)
    }

    pub fn get(&self, id: &TaskJobId) -> Result<Option<TaskJob>, DatabaseError> {
        Ok(self
            .0
            .prepare_cached("SELECT * FROM tasks WHERE id = ?1")?
            .query_row([id.as_str()], task)
            .optional()?)
    }

    /// Tasks in one state, in insertion order.
    pub fn by_status(&self, status: TaskStatus) -> Result<Vec<TaskJob>, DatabaseError> {
        let jobs = self
            .0
            .prepare_cached("SELECT * FROM tasks WHERE status = ?1 ORDER BY sequence")?
            .query_map([row::to_name(&status)?], task)?
            .collect::<Result<_, _>>()?;
        Ok(jobs)
    }

    /// What `task` waits for.
    pub fn dependencies(&self, task: &TaskJobId) -> Result<Vec<TaskDependency>, DatabaseError> {
        let dependencies = self
            .0
            .prepare_cached(
                "SELECT * FROM task_dependencies WHERE task_id = ?1 ORDER BY depends_on",
            )?
            .query_map([task.as_str()], |r| {
                Ok(TaskDependency {
                    task_id: row::id(r, "task_id")?,
                    depends_on: row::id(r, "depends_on")?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(dependencies)
    }
}

fn task(r: &Row<'_>) -> rusqlite::Result<TaskJob> {
    Ok(TaskJob {
        id: row::id(r, "id")?,
        kind: row::name(r, "kind")?,
        status: row::name(r, "status")?,
    })
}
