//! Trailing-edge event coalescing driven by injected timestamps.

use std::fmt;
use std::time::Duration;

/// Invalid debounce time input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebounceError {
    /// The supplied time precedes the last observed time.
    ClockMovedBackward,
}

impl fmt::Display for DebounceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("debounce clock moved backward")
    }
}

impl std::error::Error for DebounceError {}

/// Coalesces triggers into a single notification after a quiet interval.
///
/// Timestamps must be nondecreasing and come from one millisecond timeline.
/// The caller drives both triggering and polling. A new trigger replaces a
/// pending one, including one whose quiet interval elapsed before a poll.
#[derive(Debug)]
pub struct Debouncer {
    quiet_interval: Duration,
    last_observed_ms: Option<u64>,
    pending_since_ms: Option<u64>,
}

impl Debouncer {
    /// Creates an idle debouncer. A zero quiet interval permits immediate polls.
    #[must_use]
    pub fn new(quiet_ms: u64) -> Self {
        Self {
            quiet_interval: Duration::from_millis(quiet_ms),
            last_observed_ms: None,
            pending_since_ms: None,
        }
    }

    /// Records a trigger and restarts the quiet interval.
    ///
    /// # Errors
    ///
    /// Returns an error without changing state if time moves backward.
    pub fn trigger(&mut self, now_ms: u64) -> Result<(), DebounceError> {
        self.observe_time(now_ms)?;
        self.pending_since_ms = Some(now_ms);
        Ok(())
    }

    /// Returns `true` once when a pending trigger's quiet interval has elapsed.
    ///
    /// Returns `false` while idle or before the interval elapses. An exact
    /// interval boundary is ready. A successful notification clears the trigger.
    ///
    /// # Errors
    ///
    /// Returns an error without changing state if time moves backward.
    pub fn poll(&mut self, now_ms: u64) -> Result<bool, DebounceError> {
        self.observe_time(now_ms)?;
        let ready = self.pending_since_ms.is_some_and(|started_ms| {
            Duration::from_millis(now_ms.saturating_sub(started_ms)) >= self.quiet_interval
        });
        if ready {
            self.pending_since_ms = None;
        }
        Ok(ready)
    }

    /// Clears a pending trigger, returning whether one was present.
    pub fn cancel(&mut self) -> bool {
        self.pending_since_ms.take().is_some()
    }

    fn observe_time(&mut self, now_ms: u64) -> Result<(), DebounceError> {
        if self
            .last_observed_ms
            .is_some_and(|last_ms| now_ms < last_ms)
        {
            return Err(DebounceError::ClockMovedBackward);
        }
        self.last_observed_ms = Some(now_ms);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let mut debounce = Debouncer::new(10);
        assert_eq!(debounce.poll(1), Ok(false));
        assert_eq!(debounce.trigger(0), Err(DebounceError::ClockMovedBackward));
        assert_eq!(debounce.trigger(1), Ok(()));
        assert_eq!(debounce.poll(10), Ok(false));
        assert_eq!(debounce.trigger(10), Ok(()));
        assert_eq!(debounce.poll(19), Ok(false));
        assert_eq!(debounce.trigger(18), Err(DebounceError::ClockMovedBackward));
        assert_eq!(debounce.poll(18), Err(DebounceError::ClockMovedBackward));
        assert_eq!(debounce.poll(20), Ok(true));
        assert_eq!(debounce.poll(20), Ok(false));
        assert!(!debounce.cancel());

        assert_eq!(debounce.trigger(21), Ok(()));
        assert_eq!(debounce.trigger(40), Ok(()));
        assert_eq!(debounce.poll(49), Ok(false));
        assert!(debounce.cancel());
        assert_eq!(debounce.poll(50), Ok(false));
        assert_eq!(debounce.trigger(49), Err(DebounceError::ClockMovedBackward));

        let mut immediate = Debouncer::new(0);
        assert_eq!(immediate.trigger(u64::MAX), Ok(()));
        assert_eq!(immediate.poll(u64::MAX), Ok(true));
        assert_eq!(immediate.poll(u64::MAX), Ok(false));
        let mut long = Debouncer::new(u64::MAX);
        assert_eq!(long.trigger(0), Ok(()));
        assert_eq!(long.poll(u64::MAX), Ok(true));
    }
}
