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

#[test]
fn externally_advanced_progress_does_not_abort_the_worker_or_the_next_job() {
    let service = Service::start(NonZeroUsize::MIN).expect("start service");
    let request = |command| {
        service
            .request(command)
            .expect("admitted")
            .blocking_recv()
            .expect("reply")
    };
    let submit = |id| {
        assert_eq!(
            request(Command::Submit {
                id,
                scheduled_at: 0,
                now: 0
            }),
            Reply::Submitted {
                id,
                dispatch: Ok(Dispatch::Accepted)
            }
        );
    };
    submit(11);
    for _ in 0..200 {
        if service.snapshot().jobs[&11].state == JobState::Running {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert_eq!(request(Command::Pause), Reply::Paused);
    assert_eq!(service.snapshot().jobs[&11].state, JobState::Running);
    submit(12);
    let progress = |percent| {
        request(Command::ReportProgress {
            id: 11,
            progress: percent,
        })
    };
    assert_eq!(
        progress(99),
        Reply::ProgressReported {
            id: 11,
            result: Ok(())
        }
    );
    assert_eq!(
        progress(30),
        Reply::ProgressReported {
            id: 11,
            result: Err(RunnerError::InvalidProgress)
        }
    );
    assert_eq!(
        progress(100),
        Reply::ProgressReported {
            id: 11,
            result: Err(RunnerError::InvalidProgress)
        }
    );
    assert_eq!(service.snapshot().jobs[&11].progress, 99);
    assert_eq!(request(Command::Resume), Reply::Resumed);
    for _ in 0..500 {
        if service.snapshot().jobs[&11].state != JobState::Running {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert_eq!(service.snapshot().jobs[&11].state, JobState::Completed);
    assert_eq!(
        progress(20),
        Reply::ProgressReported {
            id: 11,
            result: Err(RunnerError::InvalidState)
        }
    );
    let report = service.shutdown().expect("join");
    assert_eq!(report.worker_failure, None);
    assert_eq!(report.jobs[&12], JobState::Completed);
}
