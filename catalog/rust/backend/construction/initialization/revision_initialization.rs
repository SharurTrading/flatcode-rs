//! Cache both successful and failed initialization within one configuration revision.

/// A cached initialization outcome identified by a caller-supplied revision.
///
/// Equal revisions must describe the same configuration and initializer
/// semantics. Only the most recently requested revision is retained. A
/// different revision triggers fresh initialization, even if its number is
/// lower. Access is synchronous and exclusive.
pub struct RevisionInitialization<T, E> {
    cached: Option<(u64, Result<T, E>)>,
}

impl<T, E> Default for RevisionInitialization<T, E> {
    fn default() -> Self {
        Self { cached: None }
    }
}

impl<T, E> RevisionInitialization<T, E> {
    /// Creates an empty initialization cache.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the existing outcome for this revision or evaluates and stores
    /// a new outcome.
    ///
    /// # Errors
    /// Returns the cached or newly produced initialization error by reference.
    /// Failures are reused at the same revision just like successes.
    ///
    /// # Panics
    /// Panics from caller initialization or destructors propagate.
    pub fn get(
        &mut self,
        revision: u64,
        initialize: impl FnOnce() -> Result<T, E>,
    ) -> Result<&T, &E> {
        let (_, outcome) = if self
            .cached
            .as_ref()
            .is_some_and(|entry| entry.0 != revision)
        {
            self.cached.insert((revision, initialize()))
        } else {
            self.cached.get_or_insert_with(|| (revision, initialize()))
        };
        outcome.as_ref()
    }

    /// Removes and returns the cached revision and outcome, allowing a retry
    /// even at the same revision.
    pub fn clear(&mut self) -> Option<(u64, Result<T, E>)> {
        self.cached.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn same_revision_reuses_success_without_running_another_initializer() {
        let attempts = Cell::new(0);
        let mut cache = RevisionInitialization::new();
        let compile = || {
            attempts.set(attempts.get() + 1);
            Ok::<_, ()>(format!("rule {}", attempts.get()))
        };

        assert_eq!(cache.get(3, compile).map(String::as_str), Ok("rule 1"));
        assert_eq!(cache.get(3, compile).map(String::as_str), Ok("rule 1"));
        assert_eq!(attempts.get(), 1);
    }

    #[test]
    fn retries_cached_error_only_after_clear_or_revision_change() {
        let mut cache = RevisionInitialization::<&str, &str>::new();
        assert_eq!(
            cache.get(9, || Err("invalid configuration")),
            Err(&"invalid configuration")
        );
        assert_eq!(cache.get(9, || Ok("unused")), Err(&"invalid configuration"));
        assert_eq!(cache.clear(), Some((9, Err("invalid configuration"))));
        assert_eq!(cache.get(9, || Err("still invalid")), Err(&"still invalid"));
        assert_eq!(cache.get(10, || Ok("ready")), Ok(&"ready"));
    }

    #[test]
    fn retains_only_latest_requested_revision_including_lower_revisions() {
        let mut cache = RevisionInitialization::<&str, ()>::default();

        assert_eq!(cache.get(8, || Ok("active")), Ok(&"active"));
        assert_eq!(cache.get(2, || Ok("historical")), Ok(&"historical"));
        assert_eq!(cache.get(8, || Ok("rebuilt active")), Ok(&"rebuilt active"));
        assert_eq!(cache.clear(), Some((8, Ok("rebuilt active"))));
        assert_eq!(cache.clear(), None);
    }

    #[test]
    fn failure_at_new_revision_does_not_return_prior_success() {
        let mut cache = RevisionInitialization::new();
        assert_eq!(cache.get(1, || Ok("old schema")), Ok(&"old schema"));
        assert_eq!(
            cache.get(2, || Err("incompatible schema")),
            Err(&"incompatible schema")
        );
        assert_eq!(cache.get(2, || Ok("ignored")), Err(&"incompatible schema"));
    }
}
