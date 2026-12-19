//! Reuse a derived artifact while the identity of its source snapshot is unchanged.

use std::rc::{Rc, Weak};

/// A one-entry memo of derived artifacts keyed by source allocation identity.
///
/// A source must be logically immutable while it keeps the same identity;
/// the caller must not change the projection's meaning without clearing the
/// memo. The memo does not hold the source strongly. Artifact handles already
/// returned to callers survive cache replacement and clearing.
pub struct ProjectionMemo<S: ?Sized, T> {
    cached: Option<(Weak<S>, Rc<T>)>,
}

impl<S: ?Sized, T> Default for ProjectionMemo<S, T> {
    fn default() -> Self {
        Self { cached: None }
    }
}

impl<S: ?Sized, T> ProjectionMemo<S, T> {
    /// Creates an empty memo.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Reuses the current artifact when the source is the same allocation.
    /// Otherwise, computes a new artifact once and replaces the cached entry.
    ///
    /// # Errors
    /// Returns the projection error without replacing the previously cached
    /// artifact if the projection fails.
    ///
    /// # Panics
    /// Panics from the projection or destructors propagate.
    pub fn get<E>(
        &mut self,
        source: &Rc<S>,
        project: impl FnOnce(&S) -> Result<T, E>,
    ) -> Result<Rc<T>, E> {
        let identity = Rc::downgrade(source);
        if let Some((previous, artifact)) = &self.cached
            && previous.ptr_eq(&identity)
        {
            return Ok(Rc::clone(artifact));
        }

        let artifact = Rc::new(project(source)?);
        self.cached = Some((identity, Rc::clone(&artifact)));
        Ok(artifact)
    }

    /// Removes and returns the cached artifact, permitting recalculation
    /// even for the same source.
    pub fn clear(&mut self) -> Option<Rc<T>> {
        self.cached.take().map(|(_, artifact)| artifact)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn cloned_source_handle_reuses_same_artifact_and_skips_projection() {
        let source = Rc::new(String::from("daily report"));
        let same_source = Rc::clone(&source);
        let calls = Cell::new(0);
        let project = |text: &String| {
            calls.set(calls.get() + 1);
            Ok::<_, ()>(text.len())
        };
        let mut memo = ProjectionMemo::new();

        let artifact = memo.get(&source, project).expect("project");
        let repeat = memo.get(&same_source, project).expect("reuse");
        assert!(Rc::ptr_eq(&artifact, &repeat));
        assert_eq!(*artifact, 12);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn equal_values_in_distinct_allocations_trigger_distinct_projections() {
        let first_source = Rc::new(String::from("report"));
        let second_source = Rc::new(String::from("report"));
        let mut memo = ProjectionMemo::new();

        let first = memo
            .get(&first_source, |text| Ok::<_, ()>(text.len()))
            .expect("first");
        let second = memo
            .get(&second_source, |text| Ok::<_, ()>(text.len()))
            .expect("second");
        assert_eq!(*first, *second);
        assert!(!Rc::ptr_eq(&first, &second));

        let latest = memo
            .get(&first_source, |text| Ok::<_, ()>(text.len()))
            .expect("reproject first");
        assert!(!Rc::ptr_eq(&first, &latest));
    }

    #[test]
    fn failed_projection_preserves_prior_cached_artifact() {
        let source = Rc::new(String::from("ready"));
        let invalid = Rc::new(String::from("invalid"));
        let mut memo = ProjectionMemo::new();

        let artifact = memo
            .get(&source, |text| Ok::<_, &str>(text.len()))
            .expect("valid");
        assert_eq!(memo.get(&invalid, |_| Err("unreadable")), Err("unreadable"));
        let recovered = memo
            .get(&source, |_| Err::<usize, _>("must reuse"))
            .expect("reuse prior");
        assert!(Rc::ptr_eq(&artifact, &recovered));
    }

    #[test]
    fn memo_does_not_keep_source_alive_and_clearing_does_not_invalidate_handles() {
        let source: Rc<str> = Rc::from("report");
        let weak_source = Rc::downgrade(&source);
        let mut memo = ProjectionMemo::new();

        let artifact = memo
            .get(&source, |text| Ok::<_, ()>(text.len()))
            .expect("project");
        drop(source);
        assert!(weak_source.upgrade().is_none());

        let cleared = memo.clear().expect("cached projection");
        assert!(Rc::ptr_eq(&artifact, &cleared));
        assert_eq!(*artifact, 6);
        assert!(memo.clear().is_none());
    }

    #[test]
    fn clearing_allows_new_projection_of_unchanged_source_identity() {
        let source = Rc::new("report");
        let mut memo = ProjectionMemo::new();

        let first = memo.get(&source, |_| Ok::<_, ()>(1)).expect("first");
        assert!(memo.clear().is_some());
        let second = memo
            .get(&source, |_| Ok::<_, ()>(2))
            .expect("fresh projection");
        assert_eq!((*first, *second), (1, 2));
    }
}
