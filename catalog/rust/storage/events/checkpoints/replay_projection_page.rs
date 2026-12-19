//! Replay a retained event page atomically into its checkpointed projection.
use crate::{
    checkpointed_projection::{CheckpointedProjection, ProjectionError},
    retained_event_log::RetainedEventLog,
};
use std::num::NonZeroUsize;

/// Rejection of a projection replay page.
#[derive(Debug, PartialEq, Eq)]
pub enum ReplayError<E> {
    /// Projection offset is outside retained history.
    HistoryUnavailable,
    /// Projection rejected the page.
    Projection(ProjectionError<E>),
}

/// Reads and applies one bounded page from the projection's next offset,
/// returning the number applied. Zero indicates that it is at source head.
/// # Errors
/// Returns unavailable history or reducer error, preserving projection and cursor.
pub fn replay_projection_page<S: Clone, T, E>(
    log: &RetainedEventLog<T>,
    projection: &mut CheckpointedProjection<S>,
    limit: NonZeroUsize,
    reduce: impl FnMut(&mut S, &T) -> Result<(), E>,
) -> Result<usize, ReplayError<E>> {
    let start = projection.next();
    let page = log
        .page(start, limit)
        .ok_or(ReplayError::HistoryUnavailable)?;
    projection
        .apply(start, page, reduce)
        .map_err(ReplayError::Projection)?;
    Ok(page.len())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn successive_replay_pages_advance_checkpoint_without_duplicate_application() {
        let mut log = RetainedEventLog::new(5);
        assert_eq!(log.append(5, vec![1, 2, 3]), Ok(8));
        let mut projection = CheckpointedProjection::new(Vec::new(), 5);
        let reduce = |state: &mut Vec<i32>, event: &i32| {
            state.push(*event);
            Ok::<_, ()>(())
        };
        assert_eq!(
            replay_projection_page(
                &log,
                &mut projection,
                NonZeroUsize::new(2).expect("positive"),
                reduce
            ),
            Ok(2)
        );
        assert_eq!(
            replay_projection_page(&log, &mut projection, NonZeroUsize::MAX, reduce),
            Ok(1)
        );
        assert_eq!(
            replay_projection_page(&log, &mut projection, NonZeroUsize::MAX, reduce),
            Ok(0)
        );
        assert_eq!(projection.state(), &vec![1, 2, 3]);
        assert_eq!(projection.next(), 8);
    }
    #[test]
    fn pruned_history_requires_recovery_and_does_not_call_reducer() {
        let mut log = RetainedEventLog::new(5);
        assert_eq!(log.append(5, vec![1, 2]), Ok(7));
        assert!(log.prune_before(6));
        let mut projection = CheckpointedProjection::new(0, 5);
        assert_eq!(
            replay_projection_page(&log, &mut projection, NonZeroUsize::MAX, |_, _| Err(
                "must not run"
            )),
            Err(ReplayError::HistoryUnavailable)
        );
        assert_eq!(projection.state(), &0);
        assert_eq!(projection.next(), 5);
    }
    #[test]
    fn failed_reducer_preserves_checkpoint_and_page_is_retryable() {
        let mut log = RetainedEventLog::new(0);
        assert_eq!(log.append(0, vec![1, 2]), Ok(2));
        let mut projection = CheckpointedProjection::new(Vec::new(), 0);
        let failed =
            replay_projection_page(&log, &mut projection, NonZeroUsize::MAX, |state, event| {
                state.push(*event);
                if *event == 2 { Err("failed") } else { Ok(()) }
            });
        assert_eq!(
            failed,
            Err(ReplayError::Projection(ProjectionError::Reducer("failed")))
        );
        assert_eq!(projection.next(), 0);
        assert_eq!(projection.state(), &Vec::<u8>::new());
        assert_eq!(
            replay_projection_page(&log, &mut projection, NonZeroUsize::MAX, |state, event| {
                state.push(*event);
                Ok::<_, ()>(())
            }),
            Ok(2)
        );
        assert_eq!(projection.state(), &vec![1, 2]);
    }
}
