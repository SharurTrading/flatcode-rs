//! Reject results produced for a superseded generation of work.

/// A token identifying one generation issued by a [`GenerationGuard`].
///
/// Tokens are plain values: a token is only meaningful for the guard that
/// issued it, and equal values from different guards compare equal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Generation(u64);

impl Generation {
    /// Returns the generation number; the initial generation is 0.
    #[must_use]
    pub fn value(self) -> u64 {
        self.0
    }
}

/// Issues generation tokens and rejects tokens from earlier generations.
///
/// The guard starts at generation 0, which is current until the first
/// [`GenerationGuard::begin`]. Each `begin` starts a new generation and
/// thereby invalidates every earlier token. The counter saturates at
/// `u64::MAX`, where further `begin` calls keep returning that generation.
#[derive(Debug)]
pub struct GenerationGuard {
    current: u64,
}

impl GenerationGuard {
    /// Creates a guard at generation 0.
    #[must_use]
    pub fn new() -> Self {
        Self { current: 0 }
    }

    /// Starts a new generation, invalidating previous tokens, and returns it.
    pub fn begin(&mut self) -> Generation {
        self.current = self.current.saturating_add(1);
        Generation(self.current)
    }

    /// Returns the current generation without starting a new one.
    #[must_use]
    pub fn current(&self) -> Generation {
        Generation(self.current)
    }

    /// Reports whether `token` belongs to the current generation.
    #[must_use]
    pub fn is_current(&self, token: Generation) -> bool {
        token.0 == self.current
    }
}

impl Default for GenerationGuard {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initial_generation_is_zero_and_current() {
        let guard = GenerationGuard::new();
        assert_eq!(guard.current().value(), 0);
        assert!(guard.is_current(guard.current()));
    }

    #[test]
    fn begin_increments_and_invalidates_previous_token() {
        let mut guard = GenerationGuard::new();
        let initial = guard.current();
        let first = guard.begin();
        assert_eq!(first.value(), 1);
        assert!(guard.is_current(first));
        assert!(!guard.is_current(initial));
    }

    #[test]
    fn only_the_latest_of_several_generations_is_current() {
        let mut guard = GenerationGuard::default();
        let first = guard.begin();
        let second = guard.begin();
        let third = guard.begin();
        assert_eq!((first.value(), second.value(), third.value()), (1, 2, 3));
        assert!(!guard.is_current(first));
        assert!(!guard.is_current(second));
        assert!(guard.is_current(third));
        assert_eq!(guard.current(), third);
    }

    #[test]
    fn current_does_not_start_a_new_generation() {
        let mut guard = GenerationGuard::new();
        let issued = guard.begin();
        assert_eq!(guard.current(), issued);
        assert_eq!(guard.current(), issued);
        assert!(guard.is_current(issued));
    }

    #[test]
    fn begin_saturates_at_maximum() {
        let mut guard = GenerationGuard { current: u64::MAX };
        let saturated = guard.begin();
        assert_eq!(saturated.value(), u64::MAX);
        assert_eq!(guard.begin(), saturated);
        assert!(guard.is_current(saturated));
    }

    #[test]
    fn stale_result_token_is_rejected_after_new_work_begins() {
        let mut guard = GenerationGuard::new();
        let work = guard.begin();
        let newer_work = guard.begin();
        // A late result carrying `work` must not be applied.
        assert!(!guard.is_current(work));
        assert!(guard.is_current(newer_work));
    }
}
