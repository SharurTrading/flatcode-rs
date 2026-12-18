//! Nonblocking admission control using scoped permits.

use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A concurrency limit must be positive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroLimit;

impl fmt::Display for ZeroLimit {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("concurrency limit must be positive")
    }
}

impl std::error::Error for ZeroLimit {}

/// An atomic, in-memory limit on concurrent permits held by callers.
///
/// Hold each permit for the entire admitted operation. Dropping it frees a
/// slot. Forgetting a permit permanently consumes its slot. Acquisition does
/// not wait for available capacity or promise fairness among callers.
///
/// ```
/// use app_components::concurrency_limit::ConcurrencyLimit;
/// let limit = ConcurrencyLimit::new(1)?;
/// let permit = limit.try_acquire();
/// assert!(permit.is_some());
/// assert!(limit.try_acquire().is_none());
/// drop(permit);
/// assert!(limit.try_acquire().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct ConcurrencyLimit {
    limit: usize,
    active: AtomicUsize,
}

impl ConcurrencyLimit {
    /// Creates a limiter with no outstanding permits.
    ///
    /// # Errors
    /// Returns an error if the limit is zero.
    pub fn new(limit: usize) -> Result<Self, ZeroLimit> {
        if limit == 0 {
            return Err(ZeroLimit);
        }
        Ok(Self {
            limit,
            active: AtomicUsize::new(0),
        })
    }

    /// Reserves a permit if a slot is available, returning `None` at capacity.
    pub fn try_acquire(&self) -> Option<Permit<'_>> {
        self.active
            .try_update(Ordering::AcqRel, Ordering::Acquire, |active| {
                (active < self.limit).then(|| active.saturating_add(1))
            })
            .ok()?;
        Some(Permit { owner: self })
    }

    /// Returns a snapshot of the number of reserved permits.
    #[must_use]
    pub fn active(&self) -> usize {
        self.active.load(Ordering::Acquire)
    }
}

/// A single admission that automatically releases its slot on drop.
#[must_use = "hold the permit for the duration of the admitted operation"]
#[derive(Debug)]
pub struct Permit<'a> {
    owner: &'a ConcurrencyLimit,
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        self.owner.active.fetch_sub(1, Ordering::AcqRel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Barrier;
    use std::thread;

    #[test]
    fn rejects_zero_limit() {
        assert!(matches!(ConcurrencyLimit::new(0), Err(ZeroLimit)));
    }

    #[test]
    fn dropping_permits_reopens_capacity() {
        let limit = ConcurrencyLimit::new(2).expect("positive permit limit");
        assert_eq!(limit.active(), 0);
        let first = limit.try_acquire().expect("permit is available");
        let second = limit.try_acquire().expect("permit is available");
        assert_eq!(limit.active(), 2);
        assert!(limit.try_acquire().is_none());
        assert_eq!(limit.active(), 2);
        drop(first);
        assert_eq!(limit.active(), 1);
        {
            let replacement = limit.try_acquire().expect("permit is available");
            assert_eq!(limit.active(), 2);
            assert!(limit.try_acquire().is_none());
            drop(replacement);
        }
        drop(second);
        assert_eq!(limit.active(), 0);
    }

    #[test]
    fn racing_threads_share_one_permit() {
        let single = ConcurrencyLimit::new(1).expect("positive permit limit");
        let start = Barrier::new(2);
        let (first, second) = thread::scope(|scope| {
            let first = scope.spawn(|| {
                start.wait();
                single.try_acquire()
            });
            let second = scope.spawn(|| {
                start.wait();
                single.try_acquire()
            });
            (
                first.join().expect("test thread completes normally"),
                second.join().expect("test thread completes normally"),
            )
        });
        assert_ne!(first.is_some(), second.is_some());
        assert_eq!(single.active(), 1);
        drop(first);
        drop(second);
        assert_eq!(single.active(), 0);
        assert!(single.try_acquire().is_some());
    }

    #[test]
    fn maximum_limit_tracks_acquisitions_without_overflow() {
        let maximum = ConcurrencyLimit::new(usize::MAX).expect("positive permit limit");
        let permit = maximum.try_acquire().expect("permit is available");
        assert_eq!(maximum.active(), 1);
        drop(permit);
        assert_eq!(maximum.active(), 0);
    }
}
