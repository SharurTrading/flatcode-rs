//! A capacity validated against Tokio's bounded channel maximum.

use std::{fmt, num::NonZeroUsize};

use tokio::sync::Semaphore;

/// The requested channel capacity is zero or exceeds Tokio's maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidCapacity;

impl fmt::Display for InvalidCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("mailbox capacity must be between 1 and Tokio's maximum")
    }
}

impl std::error::Error for InvalidCapacity {}

/// Capacity accepted by bounded Tokio MPSC channels.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MailboxCapacity(NonZeroUsize);

impl MailboxCapacity {
    /// Creates a validated channel capacity.
    ///
    /// # Errors
    /// Returns an error for zero or a count above Tokio's maximum.
    pub fn new(capacity: usize) -> Result<Self, InvalidCapacity> {
        let capacity = NonZeroUsize::new(capacity).ok_or(InvalidCapacity)?;
        if capacity.get() > Semaphore::MAX_PERMITS {
            return Err(InvalidCapacity);
        }
        Ok(Self(capacity))
    }

    /// Returns the number of buffered entries.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_capacity_outside_tokio_range() {
        assert_eq!(MailboxCapacity::new(0), Err(InvalidCapacity));
        assert_eq!(MailboxCapacity::new(usize::MAX), Err(InvalidCapacity));
    }

    #[test]
    fn accepts_minimum_and_maximum_channel_capacity() {
        assert_eq!(
            MailboxCapacity::new(1)
                .expect("valid test configuration")
                .get(),
            1
        );
        let capacity =
            MailboxCapacity::new(Semaphore::MAX_PERMITS).expect("valid mailbox capacity");
        let (sender, _receiver) = tokio::sync::mpsc::channel::<()>(capacity.get());
        assert_eq!(sender.capacity(), capacity.get());
    }
}
