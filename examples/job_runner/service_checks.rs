//! Check the public command boundary without a desktop client.

use std::num::NonZeroUsize;

use super::{
    runner::{Dispatch, JobState, RunnerError},
    service::{Command, Reply, Service, ServiceError},
};

#[test]
fn commands_publish_before_reply_and_shutdown_closes_intake() {
    let service = Service::start(NonZeroUsize::MIN).expect("start worker");
    let request = |command| {
        service
            .request(command)
            .expect("request admitted")
            .blocking_recv()
            .expect("reply")
    };
    assert_eq!(request(Command::Pause), Reply::Paused);
    let submit = |id| {
        request(Command::Submit {
            id,
            scheduled_at: 420,
            now: 420,
        })
    };
    assert_eq!(
        submit(7),
        Reply::Submitted {
            id: 7,
            dispatch: Ok(Dispatch::Accepted)
        }
    );
    assert_eq!(
        submit(9),
        Reply::Submitted {
            id: 9,
            dispatch: Err(RunnerError::Full)
        }
    );
    let before = service.snapshot();
    assert_eq!(before.cancelled_count(), 0);
    assert!(before.paused);
    assert_eq!(before.jobs[&7].state, JobState::Queued);
    assert_eq!(before.jobs[&9].state, JobState::Pending);
    assert_eq!(
        request(Command::Cancel { id: 7 }),
        Reply::Cancelled {
            id: 7,
            result: Ok(())
        }
    );
    let after = service.snapshot();
    assert_eq!(after.cancelled_count(), 1);
    assert!(after.revision > before.revision);
    assert_eq!(after.jobs[&7].state, JobState::Cancelled);
    assert_eq!(request(Command::Shutdown), Reply::ShuttingDown);
    assert!(matches!(
        service.request(Command::Resume),
        Err(ServiceError::Closed)
    ));
    let report = service.shutdown().expect("joined worker");
    assert_eq!(report.jobs[&7], JobState::Cancelled);
    assert_eq!(report.jobs[&9], JobState::Pending);
    assert_eq!(report.worker_failure, None);
}
