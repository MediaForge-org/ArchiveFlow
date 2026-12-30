//! Every public model survives JSON unchanged.

use af_archive::TaskJobId;
use af_task_engine::{TaskDependency, TaskJob, TaskKind, TaskStatus};

#[test]
fn models_round_trip() {
    let job = TaskJob {
        id: TaskJobId::new("t1").unwrap(),
        kind: TaskKind::Backup,
        status: TaskStatus::Paused,
    };
    let json = serde_json::to_string(&job).unwrap();
    assert_eq!(serde_json::from_str::<TaskJob>(&json).unwrap(), job);

    let dependency = TaskDependency {
        task_id: TaskJobId::new("t2").unwrap(),
        depends_on: job.id,
    };
    let json = serde_json::to_string(&dependency).unwrap();
    assert_eq!(
        serde_json::from_str::<TaskDependency>(&json).unwrap(),
        dependency
    );
}
