use std::collections::HashMap;

use af_archive::TaskJobId;
use thiserror::Error;

use crate::{TaskDependency, TaskJob, TaskStatus};

#[derive(Debug, Error, PartialEq, Eq)]
pub enum TaskGraphError {
    #[error("dependency refers to unknown task {}", .0.as_str())]
    UnknownTask(TaskJobId),
    #[error("task dependency graph contains a cycle")]
    CyclicDependency,
}

/// Returns the pending tasks whose dependencies are all `Completed`, in the
/// order of `jobs`. A downstream failure never forces completed upstream
/// tasks to redo work, because this only ever looks forward.
pub fn ready_tasks(
    jobs: &[TaskJob],
    dependencies: &[TaskDependency],
) -> Result<Vec<TaskJobId>, TaskGraphError> {
    let graph = Graph::new(jobs, dependencies)?;
    graph.assert_acyclic()?;

    Ok(jobs
        .iter()
        .zip(&graph.upstream)
        .filter(|(job, upstream)| {
            job.status == TaskStatus::Pending
                && upstream
                    .iter()
                    .all(|&index| jobs[index].status == TaskStatus::Completed)
        })
        .map(|(job, _)| job.id.clone())
        .collect())
}

/// Edges in both directions, as indices into the job list.
struct Graph {
    upstream: Vec<Vec<usize>>,
    downstream: Vec<Vec<usize>>,
}

impl Graph {
    fn new(jobs: &[TaskJob], dependencies: &[TaskDependency]) -> Result<Self, TaskGraphError> {
        let index_by_id: HashMap<_, _> = jobs
            .iter()
            .enumerate()
            .map(|(index, job)| (&job.id, index))
            .collect();
        let index_of = |id: &TaskJobId| {
            index_by_id
                .get(id)
                .copied()
                .ok_or_else(|| TaskGraphError::UnknownTask(id.clone()))
        };

        let mut graph = Self {
            upstream: vec![Vec::new(); jobs.len()],
            downstream: vec![Vec::new(); jobs.len()],
        };
        for dependency in dependencies {
            let task = index_of(&dependency.task_id)?;
            let depends_on = index_of(&dependency.depends_on)?;
            graph.upstream[task].push(depends_on);
            graph.downstream[depends_on].push(task);
        }
        Ok(graph)
    }

    /// Kahn's algorithm: tasks left over after repeatedly removing those
    /// without open dependencies are part of, or behind, a cycle.
    fn assert_acyclic(&self) -> Result<(), TaskGraphError> {
        let mut open: Vec<_> = self.upstream.iter().map(Vec::len).collect();
        let mut free: Vec<_> = (0..open.len()).filter(|&index| open[index] == 0).collect();
        let mut removed = 0;
        while let Some(index) = free.pop() {
            removed += 1;
            for &next in &self.downstream[index] {
                open[next] -= 1;
                if open[next] == 0 {
                    free.push(next);
                }
            }
        }
        if removed == open.len() {
            Ok(())
        } else {
            Err(TaskGraphError::CyclicDependency)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::TaskKind;

    fn id(suffix: &str) -> TaskJobId {
        TaskJobId::new(suffix).unwrap()
    }

    fn job(suffix: &str, status: TaskStatus) -> TaskJob {
        TaskJob {
            id: id(suffix),
            kind: TaskKind::DownloadMedia,
            status,
        }
    }

    fn edges(pairs: &[(&str, &str)]) -> Vec<TaskDependency> {
        pairs
            .iter()
            .map(|(task, depends_on)| TaskDependency {
                task_id: id(task),
                depends_on: id(depends_on),
            })
            .collect()
    }

    #[test]
    fn a_task_becomes_ready_once_its_dependency_completes() {
        let dependencies = edges(&[("resolve", "discover")]);
        for (status, expected) in [
            (TaskStatus::Pending, "discover"),
            (TaskStatus::Completed, "resolve"),
        ] {
            let jobs = [job("discover", status), job("resolve", TaskStatus::Pending)];
            assert_eq!(ready_tasks(&jobs, &dependencies), Ok(vec![id(expected)]));
        }
    }

    #[test]
    fn downstream_failure_does_not_reset_completed_upstream_dependency() {
        let jobs = [
            job("download", TaskStatus::Completed),
            job("verify", TaskStatus::Failed),
        ];
        assert_eq!(
            ready_tasks(&jobs, &edges(&[("verify", "download")])),
            Ok(vec![])
        );
    }

    #[test]
    fn diamond_shaped_dependencies_are_not_mistaken_for_a_cycle() {
        let jobs = [
            job("a", TaskStatus::Pending),
            job("b", TaskStatus::Completed),
            job("c", TaskStatus::Completed),
            job("d", TaskStatus::Completed),
        ];
        let dependencies = edges(&[("a", "b"), ("a", "c"), ("b", "d"), ("c", "d")]);
        assert_eq!(ready_tasks(&jobs, &dependencies), Ok(vec![id("a")]));
    }

    #[test]
    fn rejects_a_dependency_on_an_unknown_task() {
        let jobs = [job("resolve", TaskStatus::Pending)];
        assert_eq!(
            ready_tasks(&jobs, &edges(&[("resolve", "ghost")])),
            Err(TaskGraphError::UnknownTask(id("ghost")))
        );
    }

    #[test]
    fn rejects_cycles() {
        let jobs = [
            job("a", TaskStatus::Pending),
            job("b", TaskStatus::Pending),
            job("c", TaskStatus::Pending),
        ];
        for pairs in [&[("a", "b"), ("b", "a")][..], &[("c", "c")][..]] {
            assert_eq!(
                ready_tasks(&jobs, &edges(pairs)),
                Err(TaskGraphError::CyclicDependency)
            );
        }
    }
}
