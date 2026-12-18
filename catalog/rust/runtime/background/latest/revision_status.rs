//! Correlated background-job states that exclude obsolete results from rendering.

use crate::revision_mailbox::Revision;

/// Observable progress of a latest-input background operation.
#[derive(Debug, PartialEq, Eq)]
pub enum RevisionStatus<T> {
    /// No work has started.
    Idle,
    /// A submitted revision is being processed.
    Running(u64),
    /// A revision produced its output (which may itself be an error).
    Finished(Revision<T>),
    /// The operation for this revision was interrupted.
    Cancelled(u64),
}

/// Projects a status into the current caller revision.
#[derive(Debug, PartialEq, Eq)]
pub enum CurrentStatus<'a, T> {
    /// No input has been submitted by this caller.
    Idle,
    /// Input was submitted but its result has not yet arrived.
    Pending,
    /// Output matching the current revision.
    Finished(&'a T),
    /// Processing the current revision was cancelled.
    Cancelled,
}

impl<T> RevisionStatus<T> {
    /// Returns a status meaningful for the most recent caller submission.
    ///
    /// A stale completed, running or cancelled revision appears as pending
    /// until the caller's current revision gets a matching status.
    #[must_use]
    pub fn current(&self, expected: Option<u64>) -> CurrentStatus<'_, T> {
        let Some(expected) = expected else {
            return CurrentStatus::Idle;
        };
        match self {
            Self::Finished(result) if result.number == expected => {
                CurrentStatus::Finished(&result.value)
            }
            Self::Cancelled(number) if *number == expected => CurrentStatus::Cancelled,
            _ => CurrentStatus::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn idle_status_reflects_pending_revision() {
        assert_eq!(
            RevisionStatus::<u8>::Idle.current(None),
            CurrentStatus::Idle
        );
        assert_eq!(
            RevisionStatus::<u8>::Idle.current(Some(1)),
            CurrentStatus::Pending
        );
    }

    #[test]
    fn finished_status_matches_only_current_revision() {
        let status = RevisionStatus::Finished(Revision {
            number: 2,
            value: Err::<u8, _>("network"),
        });
        assert_eq!(
            status.current(Some(2)),
            CurrentStatus::Finished(&Err("network"))
        );
        for other in [1, 3, u64::MAX] {
            assert_eq!(status.current(Some(other)), CurrentStatus::Pending);
        }
    }

    #[test]
    fn cancelled_and_running_status_reflect_current_revision() {
        let cancelled = RevisionStatus::<u8>::Cancelled(5);
        assert_eq!(cancelled.current(Some(5)), CurrentStatus::Cancelled);
        assert_eq!(cancelled.current(Some(6)), CurrentStatus::Pending);
        assert_eq!(
            RevisionStatus::<u8>::Running(6).current(Some(6)),
            CurrentStatus::Pending
        );
    }
}
