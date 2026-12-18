use std::collections::{BTreeMap, btree_map::Entry};

use super::runner::{
    Dispatch, JobId, JobScheduler, JobSnapshot, JobState, RunnerError, WorkerFailure,
};

#[derive(Default)]
pub(super) struct JobStore {
    jobs: BTreeMap<JobId, JobSnapshot>,
}

impl JobStore {
    pub(super) fn submit(&mut self, id: JobId, scheduled_at: u64) -> Result<(), RunnerError> {
        match self.jobs.entry(id) {
            Entry::Vacant(entry) => {
                entry.insert(JobSnapshot {
                    scheduled_at,
                    state: JobState::Pending,
                    progress: 0,
                });
                Ok(())
            }
            Entry::Occupied(_) => Err(RunnerError::DuplicateJob),
        }
    }

    pub(super) fn dispatch(
        &mut self,
        scheduler: &JobScheduler,
        id: JobId,
        now: u64,
    ) -> Result<Dispatch, RunnerError> {
        let job = self.jobs.get_mut(&id).ok_or(RunnerError::UnknownJob)?;
        if job.state != JobState::Pending {
            return Err(RunnerError::InvalidState);
        }
        let dispatch = scheduler.dispatch(id, job.scheduled_at, now)?;
        if dispatch == Dispatch::Accepted {
            job.state = JobState::Queued;
        }
        Ok(dispatch)
    }

    pub(super) fn state(&self, id: JobId) -> Result<JobState, RunnerError> {
        self.jobs
            .get(&id)
            .map(|job| job.state)
            .ok_or(RunnerError::UnknownJob)
    }

    pub(super) fn snapshot(&self) -> BTreeMap<JobId, JobSnapshot> {
        self.jobs.clone()
    }

    pub(super) fn reach_milestone(&mut self, id: JobId, minimum: u8) -> Result<(), RunnerError> {
        // A newer client report may already have advanced past this worker tick.
        let observed = self.jobs.get(&id).ok_or(RunnerError::UnknownJob)?.progress;
        self.report_progress(id, minimum.max(observed))
    }

    pub(super) fn report_progress(&mut self, id: JobId, progress: u8) -> Result<(), RunnerError> {
        let job = self.jobs.get_mut(&id).ok_or(RunnerError::UnknownJob)?;
        if job.state != JobState::Running {
            return Err(RunnerError::InvalidState);
        }
        if progress < job.progress || progress >= 100 {
            return Err(RunnerError::InvalidProgress);
        }
        job.progress = progress;
        Ok(())
    }

    pub(super) fn cancel(&mut self, id: JobId) -> Result<(), RunnerError> {
        let job = self.jobs.get_mut(&id).ok_or(RunnerError::UnknownJob)?;
        if !matches!(job.state, JobState::Pending | JobState::Queued) {
            return Err(RunnerError::InvalidState);
        }
        job.state = JobState::Cancelled;
        Ok(())
    }

    pub(super) fn authorize_start(&mut self, id: JobId) -> Result<bool, WorkerFailure> {
        let job = self.jobs.get_mut(&id).ok_or(WorkerFailure::Protocol)?;
        match job.state {
            JobState::Queued => {
                job.state = JobState::Running;
                Ok(true)
            }
            JobState::Cancelled => Ok(false),
            JobState::Pending
            | JobState::Running
            | JobState::Completed
            | JobState::Failed
            | JobState::Aborted => Err(WorkerFailure::Protocol),
        }
    }

    pub(super) fn finish(
        &mut self,
        id: JobId,
        result: Result<(), WorkerFailure>,
    ) -> Result<(), WorkerFailure> {
        let job = self.jobs.get_mut(&id).ok_or(WorkerFailure::Protocol)?;
        if job.state != JobState::Running {
            return Err(WorkerFailure::Protocol);
        }
        if result.is_ok() {
            job.state = JobState::Completed;
            job.progress = 100;
        } else {
            job.state = JobState::Failed;
        }
        Ok(())
    }

    pub(super) fn finish_shutdown(&mut self) -> BTreeMap<JobId, JobState> {
        self.jobs
            .iter_mut()
            .map(|(&id, job)| {
                job.state = match job.state {
                    JobState::Queued => JobState::Aborted,
                    JobState::Running => JobState::Failed,
                    terminal_or_pending @ (JobState::Pending
                    | JobState::Completed
                    | JobState::Cancelled
                    | JobState::Failed
                    | JobState::Aborted) => terminal_or_pending,
                };
                (id, job.state)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use tokio::sync::mpsc;

    use super::*;

    #[test]
    fn start_and_result_require_the_current_dispatch() {
        let (queue, _commands) = mpsc::channel(1);
        let scheduler = JobScheduler::new(queue);
        let mut store = JobStore::default();
        store.submit(1, 10).expect("register job");
        assert_eq!(store.authorize_start(1), Err(WorkerFailure::Protocol));
        assert_eq!(store.dispatch(&scheduler, 1, 10), Ok(Dispatch::Accepted));
        assert_eq!(store.authorize_start(1), Ok(true));
        assert_eq!(store.authorize_start(1), Err(WorkerFailure::Protocol));
        store.finish(1, Ok(())).expect("complete authorized job");
        assert_eq!(
            store.finish(1, Err(WorkerFailure::Execution)),
            Err(WorkerFailure::Protocol)
        );
        assert_eq!(store.state(1), Ok(JobState::Completed));
    }
}
