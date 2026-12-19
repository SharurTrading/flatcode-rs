//! Compose a consumer cursor with all-or-nothing projection updates.
use crate::consumer_cursor::ConsumerCursor;

/// Failure to apply a batch to projection state.
#[derive(Debug, PartialEq, Eq)]
pub enum ProjectionError<E> {
    /// A gap, duplicate, or offset overflow prevents applying the batch.
    InvalidOffset,
    /// The reducer rejected an event.
    Reducer(E),
}

/// A by-value projection state and its next unapplied event offset.
#[derive(Debug)]
pub struct CheckpointedProjection<S> {
    state: S,
    cursor: ConsumerCursor,
}
impl<S: Clone> CheckpointedProjection<S> {
    /// Creates a projection from a consistent state and its checkpoint.
    #[must_use]
    pub fn new(state: S, next: u64) -> Self {
        Self {
            state,
            cursor: ConsumerCursor::new(next),
        }
    }
    /// Borrows current committed projection state.
    #[must_use]
    pub fn state(&self) -> &S {
        &self.state
    }
    /// Returns the next unapplied offset.
    #[must_use]
    pub fn next(&self) -> u64 {
        self.cursor.next()
    }
    /// Applies an entire contiguous batch on an independent candidate clone.
    /// # Errors
    /// Rejects noncontiguous start, overflow or reducer failure without
    /// committing state or cursor. Reducer must only change candidate state.
    pub fn apply<T, E>(
        &mut self,
        start: u64,
        events: &[T],
        mut reduce: impl FnMut(&mut S, &T) -> Result<(), E>,
    ) -> Result<(), ProjectionError<E>> {
        let mut cursor = self.cursor;
        let count = u64::try_from(events.len()).map_err(|_| ProjectionError::InvalidOffset)?;
        if !cursor.advance(start, count) {
            return Err(ProjectionError::InvalidOffset);
        }
        let mut candidate = self.state.clone();
        for event in events {
            reduce(&mut candidate, event).map_err(ProjectionError::Reducer)?;
        }
        self.state = candidate;
        self.cursor = cursor;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commits_batch_and_cursor_together() {
        let mut projection = CheckpointedProjection::new(Vec::new(), 4);
        assert_eq!(
            projection.apply(4, &[1, 2], |state, event| {
                state.push(*event);
                Ok::<_, ()>(())
            }),
            Ok(())
        );
        assert_eq!(projection.state(), &vec![1, 2]);
        assert_eq!(projection.next(), 6);
    }
    #[test]
    fn empty_batch_does_not_advance_at_maximum() {
        let mut projection = CheckpointedProjection::new(1, u64::MAX);
        assert_eq!(
            projection.apply::<u8, ()>(u64::MAX, &[], |_, _| Ok(())),
            Ok(())
        );
        assert_eq!(projection.next(), u64::MAX);
    }
    #[test]
    fn reducer_failure_or_wrong_offset_preserves_state_and_cursor() {
        let mut projection = CheckpointedProjection::new(Vec::new(), 4);
        assert_eq!(
            projection.apply(4, &[1, 2], |state, event| {
                state.push(*event);
                if *event == 2 {
                    Err("bad event")
                } else {
                    Ok(())
                }
            }),
            Err(ProjectionError::Reducer("bad event"))
        );
        assert_eq!(
            projection.apply::<u8, ()>(5, &[3], |state, event| {
                state.push(*event);
                Ok(())
            }),
            Err(ProjectionError::InvalidOffset)
        );
        assert_eq!(projection.state(), &Vec::<u8>::new());
        assert_eq!(projection.next(), 4);
    }
}
