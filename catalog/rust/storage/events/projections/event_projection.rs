//! Staged projection updates from contiguous events.

/// Projection failure with either sequence or reducer details.
#[derive(Debug, Eq, PartialEq)]
pub enum ProjectionError<E> {
    /// A revision did not follow its predecessor.
    NonContiguous,
    /// The reducer rejected an event.
    Reduce(E),
}

/// Materialized state and its applied-through cursor.
#[derive(Debug, Eq, PartialEq)]
pub struct EventProjection<S> {
    state: S,
    cursor: u64,
}

impl<S> EventProjection<S> {
    /// Starts from a caller-validated checkpoint.
    #[must_use]
    pub const fn new(state: S, cursor: u64) -> Self {
        Self { state, cursor }
    }

    /// Returns committed in-memory state.
    #[must_use]
    pub const fn state(&self) -> &S {
        &self.state
    }

    /// Returns the last applied event position.
    #[must_use]
    pub const fn cursor(&self) -> u64 {
        self.cursor
    }

    /// Stages a complete page through a pure reducer, then publishes the result.
    ///
    /// The reducer receives immutable state and must avoid external side effects.
    ///
    /// # Errors
    ///
    /// Leaves state and checkpoint unchanged on a gap, duplicate or reducer error.
    pub fn apply_page<T, E>(
        &mut self,
        events: &[(u64, T)],
        mut reduce: impl FnMut(&S, &T) -> Result<S, E>,
    ) -> Result<(), ProjectionError<E>> {
        let mut staged = None;
        let mut cursor = self.cursor;
        for (position, event) in events {
            if cursor.checked_add(1) != Some(*position) {
                return Err(ProjectionError::NonContiguous);
            }
            let state = staged.as_ref().unwrap_or(&self.state);
            staged = Some(reduce(state, event).map_err(ProjectionError::Reduce)?);
            cursor = *position;
        }
        if let Some(state) = staged {
            self.state = state;
            self.cursor = cursor;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_pages_preserve_state_and_valid_pages_advance_cursor() {
        let mut projection = EventProjection::new(0_u32, 0);
        let add = |state: &u32, event: &u32| state.checked_add(*event).ok_or("overflow");
        assert_eq!(
            projection.apply_page(&[(1, 2), (3, 1)], add),
            Err(ProjectionError::NonContiguous)
        );
        assert_eq!(projection.state(), &0);
        assert_eq!(
            projection.apply_page(&[(1, 2), (2, u32::MAX)], add),
            Err(ProjectionError::Reduce("overflow"))
        );
        assert_eq!(projection.cursor(), 0);
        projection
            .apply_page(&[(1, 2), (2, 1)], add)
            .expect("valid page applied");
        projection
            .apply_page(&[], add)
            .expect("empty page is valid");
        assert_eq!(projection.state(), &3);
        assert_eq!(projection.cursor(), 2);
    }
}
