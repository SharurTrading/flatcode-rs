//! Validated monotonic progress for a finite amount of work.

use std::fmt;

/// A requested progress transition is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProgressError {
    /// The requested count is lower than the current completed count.
    WouldRegress,
    /// The requested count is greater than the declared total.
    ExceedsTotal,
}

impl fmt::Display for ProgressError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WouldRegress => formatter.write_str("completed work cannot decrease"),
            Self::ExceedsTotal => formatter.write_str("completed work exceeds total"),
        }
    }
}

impl std::error::Error for ProgressError {}

/// Tracks a completed count against a fixed total expressed in the same units.
///
/// Counts are supplied by the caller, which is responsible for observing the
/// actual work performed.
#[derive(Debug)]
pub struct Progress {
    completed: u64,
    total: u64,
}

impl Progress {
    /// Creates a tracker with no completed work. A zero total is complete.
    #[must_use]
    pub fn new(total: u64) -> Self {
        Self {
            completed: 0,
            total,
        }
    }

    /// Records an absolute completed count. Repeating the current count is valid.
    ///
    /// # Errors
    ///
    /// Returns an error without changing the count if it would decrease or
    /// exceed the declared total.
    pub fn advance_to(&mut self, completed: u64) -> Result<(), ProgressError> {
        if completed < self.completed {
            return Err(ProgressError::WouldRegress);
        }
        if completed > self.total {
            return Err(ProgressError::ExceedsTotal);
        }
        self.completed = completed;
        Ok(())
    }

    /// Returns the completed count.
    #[must_use]
    pub fn completed(&self) -> u64 {
        self.completed
    }

    /// Returns the fixed total count.
    #[must_use]
    pub fn total(&self) -> u64 {
        self.total
    }

    /// Returns whether completed work equals the total.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.completed == self.total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_monotonically_within_total() {
        let mut progress = Progress::new(10);
        assert_eq!(progress.total(), 10);
        assert_eq!(progress.completed(), 0);
        assert!(!progress.is_complete());
        assert_eq!(progress.advance_to(4), Ok(()));
        assert_eq!(progress.advance_to(4), Ok(()));
        assert_eq!(progress.advance_to(3), Err(ProgressError::WouldRegress));
        assert_eq!(progress.advance_to(11), Err(ProgressError::ExceedsTotal));
        assert_eq!(progress.completed(), 4);
        assert_eq!(progress.advance_to(10), Ok(()));
        assert!(progress.is_complete());
        assert_eq!(progress.advance_to(10), Ok(()));
        assert_eq!(progress.advance_to(9), Err(ProgressError::WouldRegress));
        assert_eq!(
            progress.advance_to(u64::MAX),
            Err(ProgressError::ExceedsTotal)
        );
        assert_eq!(progress.completed(), 10);
    }

    #[test]
    fn zero_total_is_already_complete() {
        let mut empty = Progress::new(0);
        assert!(empty.is_complete());
        assert_eq!(empty.advance_to(0), Ok(()));
        assert_eq!(empty.advance_to(1), Err(ProgressError::ExceedsTotal));
    }

    #[test]
    fn accepts_maximum_total() {
        let mut max = Progress::new(u64::MAX);
        assert_eq!(max.advance_to(u64::MAX), Ok(()));
        assert!(max.is_complete());
    }
}
