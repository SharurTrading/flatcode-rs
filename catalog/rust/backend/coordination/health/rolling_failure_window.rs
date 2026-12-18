//! Bounded sliding sample window for recent operation failures.

use std::{
    collections::VecDeque,
    num::{NonZeroU64, NonZeroUsize},
};

/// Counts sampled operation outcomes.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct FailureCounts {
    /// Number of recent recorded outcomes.
    pub total: usize,
    /// Number of failures among those outcomes.
    pub failures: usize,
}

/// A sample timestamp moved backward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReversedClock;

/// Retains the most recent outcomes within a count limit and time window.
///
/// Only observations strictly younger than the configured width are retained.
/// Repeated timestamps are allowed.
#[derive(Debug)]
pub struct RollingFailureWindow {
    samples: VecDeque<(u64, bool)>,
    count: NonZeroUsize,
    width: NonZeroU64,
    latest: Option<u64>,
    failures: usize,
}

impl RollingFailureWindow {
    /// Creates an empty bounded sample window.
    #[must_use]
    pub fn new(count: NonZeroUsize, width: NonZeroU64) -> Self {
        Self {
            samples: VecDeque::new(),
            count,
            width,
            latest: None,
            failures: 0,
        }
    }

    /// Removes expired outcomes and returns the current counts.
    ///
    /// # Errors
    /// Returns an error without mutation if time moves backward.
    pub fn counts(&mut self, now: u64) -> Result<FailureCounts, ReversedClock> {
        if self.latest.is_some_and(|latest| latest > now) {
            return Err(ReversedClock);
        }
        self.latest = Some(now);
        while self
            .samples
            .front()
            .is_some_and(|(time, _)| now.saturating_sub(*time) >= self.width.get())
        {
            self.remove_oldest();
        }
        Ok(FailureCounts {
            total: self.samples.len(),
            failures: self.failures,
        })
    }

    /// Records an operation outcome, evicting old samples when necessary.
    ///
    /// # Errors
    /// Returns an error without mutation if time moves backward.
    pub fn record(&mut self, now: u64, failed: bool) -> Result<FailureCounts, ReversedClock> {
        self.counts(now)?;
        if self.samples.len() == self.count.get() {
            self.remove_oldest();
        }
        self.samples.push_back((now, failed));
        if failed {
            self.failures = self.failures.saturating_add(1);
        }
        Ok(FailureCounts {
            total: self.samples.len(),
            failures: self.failures,
        })
    }

    fn remove_oldest(&mut self) {
        if self.samples.pop_front().is_some_and(|(_, failed)| failed) {
            self.failures = self.failures.saturating_sub(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_oldest_and_expired_samples_and_rejects_reversed_clock() {
        let mut window = RollingFailureWindow::new(
            NonZeroUsize::new(2).expect("nonzero test input"),
            NonZeroU64::new(10).expect("nonzero test input"),
        );
        assert_eq!(
            window.record(0, true),
            Ok(FailureCounts {
                total: 1,
                failures: 1
            })
        );
        assert_eq!(
            window.record(0, false),
            Ok(FailureCounts {
                total: 2,
                failures: 1
            })
        );
        assert_eq!(
            window.record(5, true),
            Ok(FailureCounts {
                total: 2,
                failures: 1
            })
        );
        assert_eq!(window.record(4, true), Err(ReversedClock));
        assert_eq!(
            window.counts(10),
            Ok(FailureCounts {
                total: 1,
                failures: 1
            })
        );
        assert_eq!(window.counts(15), Ok(FailureCounts::default()));
        assert_eq!(window.counts(14), Err(ReversedClock));
    }
}
