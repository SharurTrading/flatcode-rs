//! Block test threads until a countdown reaches zero.

use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// A synchronization latch for tests, counted down to zero.
///
/// As a test double it recovers from mutex poisoning with
/// `PoisonError::into_inner`: a panicking test thread should fail its
/// own test, not wedge every thread waiting on the latch.
pub struct CountDownLatch {
    count: Mutex<usize>,
    zero: Condvar,
}

impl CountDownLatch {
    /// Create a latch that needs `count` count-downs to open.
    #[must_use]
    pub const fn new(count: usize) -> Self {
        Self {
            count: Mutex::new(count),
            zero: Condvar::new(),
        }
    }

    /// Decrement the count, saturating at zero.
    ///
    /// Returns the remaining count after this call. Reaching zero wakes
    /// every waiting thread; counting down at zero is harmless.
    pub fn count_down(&self) -> usize {
        let mut count = self.lock_count();
        *count = count.saturating_sub(1);
        let remaining = *count;
        if remaining == 0 {
            self.zero.notify_all();
        }
        remaining
    }

    /// Wait until the count reaches zero or `timeout` elapses.
    ///
    /// Returns `true` when the count is zero. A zero timeout polls the
    /// count once without waiting. The timeout bounds the whole wait:
    /// spurious wakeups recompute the time left instead of restarting
    /// the full timeout.
    // The timeout deadline needs one real clock read in this test double.
    #[allow(clippy::disallowed_methods)]
    pub fn wait_until_zero(&self, timeout: Duration) -> bool {
        let mut count = self.lock_count();
        if *count == 0 {
            return true;
        }
        if timeout.is_zero() {
            return false;
        }
        let deadline = Instant::now().checked_add(timeout);
        loop {
            let Some(remaining) = deadline.map(|end| end.saturating_duration_since(Instant::now()))
            else {
                // An unrepresentable deadline is effectively no deadline.
                count = self
                    .zero
                    .wait(count)
                    .unwrap_or_else(PoisonError::into_inner);
                if *count == 0 {
                    return true;
                }
                continue;
            };
            if remaining.is_zero() {
                return *count == 0;
            }
            let (guard, result) = self
                .zero
                .wait_timeout(count, remaining)
                .unwrap_or_else(PoisonError::into_inner);
            count = guard;
            if *count == 0 {
                return true;
            }
            if result.timed_out() {
                return false;
            }
        }
    }

    /// Return the current count.
    #[must_use]
    pub fn count(&self) -> usize {
        *self.lock_count()
    }

    /// Return whether the count has reached zero.
    #[must_use]
    pub fn is_zero(&self) -> bool {
        self.count() == 0
    }

    /// Lock the count, recovering the guard from a poisoned mutex.
    fn lock_count(&self) -> MutexGuard<'_, usize> {
        self.count.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn starts_at_zero_and_wait_returns_true_immediately() {
        let latch = CountDownLatch::new(0);
        assert_eq!(latch.count(), 0);
        assert!(latch.is_zero());
        assert!(latch.wait_until_zero(Duration::ZERO));
        assert!(latch.wait_until_zero(Duration::from_millis(50)));
    }

    #[test]
    fn wait_times_out_false_when_count_never_reaches_zero() {
        let latch = CountDownLatch::new(1);
        assert!(!latch.wait_until_zero(Duration::from_millis(20)));
        assert_eq!(latch.count(), 1);
        assert!(!latch.is_zero());
    }

    #[test]
    fn zero_timeout_polls_once_without_waiting() {
        let latch = CountDownLatch::new(2);
        assert!(!latch.wait_until_zero(Duration::ZERO));
        assert_eq!(latch.count_down(), 1);
        assert!(!latch.wait_until_zero(Duration::ZERO));
        assert_eq!(latch.count_down(), 0);
        assert!(latch.wait_until_zero(Duration::ZERO));
    }

    #[test]
    fn two_threads_count_down_to_release_the_waiter() {
        let latch = Arc::new(CountDownLatch::new(2));
        let mut workers = Vec::new();
        for _ in 0..2 {
            let worker_latch = Arc::clone(&latch);
            workers.push(thread::spawn(move || worker_latch.count_down()));
        }
        assert!(latch.wait_until_zero(Duration::from_millis(200)));
        for worker in workers {
            worker.join().expect("worker thread finishes");
        }
        assert_eq!(latch.count(), 0);
        assert!(latch.is_zero());
    }

    #[test]
    fn extra_count_down_at_zero_is_harmless() {
        let latch = CountDownLatch::new(1);
        assert_eq!(latch.count_down(), 0);
        assert_eq!(latch.count_down(), 0);
        assert_eq!(latch.count_down(), 0);
        assert_eq!(latch.count(), 0);
        assert!(latch.wait_until_zero(Duration::from_millis(20)));
    }

    #[test]
    fn count_reports_each_decrement() {
        let latch = CountDownLatch::new(3);
        assert_eq!(latch.count(), 3);
        assert_eq!(latch.count_down(), 2);
        assert_eq!(latch.count(), 2);
        assert!(!latch.is_zero());
        assert_eq!(latch.count_down(), 1);
        assert_eq!(latch.count_down(), 0);
        assert!(latch.is_zero());
    }
}
