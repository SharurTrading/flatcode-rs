//! A monotonic fencing number source that refuses wraparound.

use std::num::NonZeroU64;

/// A nonzero ownership generation, ordered by issue time within one source.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Fence(NonZeroU64);

impl Fence {
    /// Returns the generation number for persistence or comparison.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0.get()
    }
}

/// A source of strictly increasing generations.
#[derive(Debug, Default)]
pub struct FenceCounter {
    last: u64,
}

impl FenceCounter {
    /// Initializes the source after the most recently issued generation.
    ///
    /// Persist the last generation before acknowledging an external write if
    /// uniqueness must survive restart.
    #[must_use]
    pub const fn after(last: u64) -> Self {
        Self { last }
    }

    /// Issues the next generation. Exhaustion is permanent and explicit.
    pub fn issue(&mut self) -> Option<Fence> {
        let next = NonZeroU64::new(self.last.checked_add(1)?)?;
        self.last = next.get();
        Some(Fence(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issues_increasing_fences_and_resumes_after_saved_value() {
        let mut counter = FenceCounter::default();
        let first = counter.issue().expect("fence counter has room");
        let second = counter.issue().expect("fence counter has room");
        assert_eq!(first.get(), 1);
        assert!(first < second);
        let mut resumed = FenceCounter::after(second.get());
        assert!(resumed.issue().expect("fence counter has room") > second);
    }

    #[test]
    fn stops_permanently_when_fence_space_is_exhausted() {
        let mut boundary = FenceCounter::after(u64::MAX.saturating_sub(1));
        assert_eq!(
            boundary.issue().expect("fence counter has room").get(),
            u64::MAX
        );
        assert_eq!(boundary.issue(), None);
        assert_eq!(boundary.issue(), None);
    }
}
