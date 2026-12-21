//! Exchange only the latest owned value through a synchronized single-slot mailbox.

use std::sync::Mutex;

struct State<T> {
    pending: Option<T>,
    closed: bool,
}

/// Publication refusal preserves the caller's owned value.
#[derive(Debug, PartialEq, Eq)]
pub enum PublishError<T> {
    /// Mailbox is closed.
    Closed(T),
    /// Previous lock holder panicked.
    Poisoned(T),
}

/// Mailbox lock is poisoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TakeError;

/// Synchronized single-slot latest value mailbox.
pub struct SyncLatestValue<T> {
    state: Mutex<State<T>>,
}

impl<T> Default for SyncLatestValue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SyncLatestValue<T> {
    /// Construct an open mailbox without a pending value.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(State {
                pending: None,
                closed: false,
            }),
        }
    }

    /// Publish a new value and return the prior unread value, if present.
    ///
    /// # Errors
    /// A closed or poisoned mailbox returns the incoming value unchanged.
    pub fn publish(&self, value: T) -> Result<Option<T>, PublishError<T>> {
        let Ok(mut state) = self.state.lock() else {
            return Err(PublishError::Poisoned(value));
        };
        if state.closed {
            return Err(PublishError::Closed(value));
        }
        Ok(state.pending.replace(value))
    }

    /// Take the currently pending value, if any.
    ///
    /// # Errors
    /// Returns an error when the mutex is poisoned.
    pub fn take(&self) -> Result<Option<T>, TakeError> {
        let mut state = self.state.lock().map_err(|_| TakeError)?;
        Ok(state.pending.take())
    }

    /// Prevent future publication while allowing the pending value to be taken.
    ///
    /// # Errors
    /// Returns an error if the mutex is poisoned.
    pub fn close(&self) -> Result<(), TakeError> {
        let mut state = self.state.lock().map_err(|_| TakeError)?;
        state.closed = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_pending_value_and_preserves_replaced_ownership() {
        let mailbox = SyncLatestValue::new();
        assert_eq!(mailbox.publish(String::from("one")), Ok(None));
        assert_eq!(
            mailbox.publish(String::from("two")),
            Ok(Some(String::from("one")))
        );
        assert_eq!(mailbox.take(), Ok(Some(String::from("two"))));
        assert_eq!(mailbox.take(), Ok(None));
    }

    #[test]
    fn closure_rejects_new_values_but_retains_pending_snapshot() {
        let mailbox = SyncLatestValue::new();
        assert_eq!(mailbox.publish(7), Ok(None));
        assert_eq!(mailbox.close(), Ok(()));
        assert_eq!(mailbox.publish(9), Err(PublishError::Closed(9)));
        assert_eq!(mailbox.take(), Ok(Some(7)));
    }

    #[test]
    fn shares_mailbox_between_scoped_threads() {
        let mailbox = SyncLatestValue::new();
        std::thread::scope(|scope| {
            let worker = scope.spawn(|| mailbox.publish(11));
            assert_eq!(worker.join().expect("worker finished"), Ok(None));
        });
        assert_eq!(mailbox.take(), Ok(Some(11)));
    }
}
