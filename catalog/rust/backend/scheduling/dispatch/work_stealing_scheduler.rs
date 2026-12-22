//! One work deque per worker, with stealing when a worker runs dry.

use crate::work_deque::WorkDeque;
use std::fmt;

/// A scheduler must have at least one worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroWorkers;

impl fmt::Display for ZeroWorkers {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("worker count must be positive")
    }
}

impl std::error::Error for ZeroWorkers {}

/// Why an item was not submitted; preserves ownership for the caller.
pub enum SubmitError<T> {
    /// No deque exists at the submitted worker index.
    UnknownWorker(T),
}

impl<T> SubmitError<T> {
    /// Recover the rejected owned item.
    #[must_use]
    pub fn into_item(self) -> T {
        match self {
            Self::UnknownWorker(item) => item,
        }
    }
}

impl<T> fmt::Debug for SubmitError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UnknownWorker")
            .finish_non_exhaustive()
    }
}

impl<T> fmt::Display for SubmitError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("no worker exists at the submitted index")
    }
}

impl<T> std::error::Error for SubmitError<T> {}

/// Distributes work over per-worker deques with stealing between them.
///
/// Each worker pushes to and pops from its own deque, newest first,
/// which keeps its freshest work local. A worker whose deque is empty
/// steals the oldest item from the next worker in index order,
/// wrapping around, so idle workers drain the largest backlog first.
/// Every deque serializes its own operations, so each item is taken
/// exactly once even when several workers steal concurrently. Workers
/// are fixed at construction and addressed by index.
///
/// ```
/// use app_components::work_stealing_scheduler::WorkStealingScheduler;
/// let scheduler = WorkStealingScheduler::new(2)?;
/// scheduler.submit(0, "first")?;
/// scheduler.submit(0, "second")?;
/// assert_eq!(scheduler.pop_or_steal(0), Some("second"));
/// assert_eq!(scheduler.pop_or_steal(1), Some("first"));
/// assert_eq!(scheduler.pop_or_steal(1), None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct WorkStealingScheduler<T> {
    deques: Vec<WorkDeque<T>>,
}

impl<T> WorkStealingScheduler<T> {
    /// Creates `workers` empty deques.
    ///
    /// # Errors
    /// Returns [`ZeroWorkers`] when `workers` is zero.
    pub fn new(workers: usize) -> Result<Self, ZeroWorkers> {
        if workers == 0 {
            return Err(ZeroWorkers);
        }
        Ok(Self {
            deques: (0..workers).map(|_| WorkDeque::new()).collect(),
        })
    }

    /// Pushes `item` onto `worker`'s deque.
    ///
    /// # Errors
    /// Returns the item inside [`SubmitError::UnknownWorker`] when no
    /// deque exists at that index.
    pub fn submit(&self, worker: usize, item: T) -> Result<(), SubmitError<T>> {
        let Some(deque) = self.deques.get(worker) else {
            return Err(SubmitError::UnknownWorker(item));
        };
        deque.push(item);
        Ok(())
    }

    /// Pops `worker`'s newest item, or steals the oldest elsewhere.
    ///
    /// Stealing tries workers `worker + 1`, `worker + 2`, and so on,
    /// wrapping to 0. An unknown worker index takes nothing.
    pub fn pop_or_steal(&self, worker: usize) -> Option<T> {
        let own = self.deques.get(worker)?;
        if let Some(item) = own.pop() {
            return Some(item);
        }
        let after = self.deques.iter().skip(worker.saturating_add(1));
        let before = self.deques.iter().take(worker);
        after.chain(before).find_map(WorkDeque::steal)
    }

    /// Returns the number of items across every deque.
    #[must_use]
    pub fn total_len(&self) -> usize {
        self.deques
            .iter()
            .fold(0_usize, |total, deque| total.saturating_add(deque.len()))
    }

    /// Returns `worker`'s queued item count, or `None` if unknown.
    #[must_use]
    pub fn worker_len(&self, worker: usize) -> Option<usize> {
        self.deques.get(worker).map(WorkDeque::len)
    }

    /// Returns how many worker deques this scheduler holds.
    #[must_use]
    pub fn workers(&self) -> usize {
        self.deques.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_workers_is_rejected() {
        assert_eq!(
            WorkStealingScheduler::<u64>::new(0).err(),
            Some(ZeroWorkers)
        );
    }

    #[test]
    fn own_work_pops_newest_first_before_any_stealing() -> Result<(), ZeroWorkers> {
        let scheduler = WorkStealingScheduler::new(2)?;
        submit(&scheduler, 0, 1);
        submit(&scheduler, 0, 2);
        submit(&scheduler, 1, 3);
        assert_eq!(scheduler.pop_or_steal(0), Some(2));
        assert_eq!(scheduler.pop_or_steal(0), Some(1));
        assert_eq!(scheduler.worker_len(1), Some(1));
        Ok(())
    }

    #[test]
    fn an_empty_worker_steals_the_oldest_item_from_the_next_worker() -> Result<(), ZeroWorkers> {
        let scheduler = WorkStealingScheduler::new(3)?;
        submit(&scheduler, 1, 10);
        submit(&scheduler, 1, 11);
        submit(&scheduler, 2, 20);
        // Worker 0 steals worker 1's oldest item before worker 2's.
        assert_eq!(scheduler.pop_or_steal(0), Some(10));
        assert_eq!(scheduler.pop_or_steal(0), Some(11));
        assert_eq!(scheduler.pop_or_steal(0), Some(20));
        assert_eq!(scheduler.pop_or_steal(0), None);
        Ok(())
    }

    #[test]
    fn stealing_wraps_around_to_earlier_workers() -> Result<(), ZeroWorkers> {
        let scheduler = WorkStealingScheduler::new(2)?;
        submit(&scheduler, 0, 5);
        assert_eq!(scheduler.pop_or_steal(1), Some(5));
        assert_eq!(scheduler.total_len(), 0);
        Ok(())
    }

    #[test]
    fn submitting_to_an_unknown_worker_returns_the_item() -> Result<(), ZeroWorkers> {
        let scheduler = WorkStealingScheduler::new(1)?;
        let rejected = match scheduler.submit(9, 42) {
            Ok(()) => None,
            Err(error) => Some(error.into_item()),
        };
        assert_eq!(rejected, Some(42));
        assert_eq!(scheduler.pop_or_steal(9), None);
        assert_eq!(scheduler.worker_len(9), None);
        assert_eq!(scheduler.workers(), 1);
        Ok(())
    }

    #[test]
    fn lengths_track_submits_pops_and_steals() -> Result<(), ZeroWorkers> {
        let scheduler = WorkStealingScheduler::new(2)?;
        assert_eq!(scheduler.total_len(), 0);
        submit(&scheduler, 0, 1);
        submit(&scheduler, 1, 2);
        submit(&scheduler, 1, 3);
        assert_eq!(scheduler.worker_len(0), Some(1));
        assert_eq!(scheduler.worker_len(1), Some(2));
        assert_eq!(scheduler.total_len(), 3);
        assert_eq!(scheduler.pop_or_steal(0), Some(1));
        assert_eq!(scheduler.total_len(), 2);
        Ok(())
    }

    fn submit(scheduler: &WorkStealingScheduler<u64>, worker: usize, item: u64) {
        match scheduler.submit(worker, item) {
            Ok(()) => {}
            Err(error) => assert_eq!(error.into_item(), u64::MAX),
        }
    }
}
