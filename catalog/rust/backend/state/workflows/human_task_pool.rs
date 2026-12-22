//! Offer tasks to human workers whose tags match, under expiring claims.

/// One offered task and its claim state.
#[derive(Debug)]
struct Entry<G, T> {
    task_id: u64,
    required_tag: G,
    task: T,
    lease_expires_at_tick: Option<u64>,
    claim_count: usize,
}

/// A pool of tasks that workers claim by matching tags.
///
/// Tasks are claimed oldest first among those whose required tag appears in
/// the worker's tags and which are unclaimed or whose lease has expired.
/// A lease taken at `now_tick` with `lease_ticks` expires at
/// `now_tick + lease_ticks` (saturating): at that tick the task can be
/// claimed again, so a zero lease is immediately reclaimable. Task IDs are
/// sequential from 1 and saturate at `u64::MAX`. The caller supplies ticks
/// from one clock and decides what a worker does with a claimed task.
#[derive(Debug)]
pub struct HumanTaskPool<G: Eq + Clone, T> {
    entries: Vec<Entry<G, T>>,
    next_task_id: u64,
}

impl<G: Eq + Clone, T> HumanTaskPool<G, T> {
    /// Creates an empty pool.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
            next_task_id: 1,
        }
    }

    /// Offers a task requiring `tag` and returns its task ID.
    pub fn offer(&mut self, tag: G, task: T) -> u64 {
        let task_id = self.next_task_id;
        self.next_task_id = self.next_task_id.saturating_add(1);
        self.entries.push(Entry {
            task_id,
            required_tag: tag,
            task,
            lease_expires_at_tick: None,
            claim_count: 0,
        });
        task_id
    }

    /// Claims the oldest available task whose tag the worker carries.
    ///
    /// Records a lease expiring `lease_ticks` after `now_tick` and counts
    /// the claim. Returns the task ID and a borrow of the task, or `None`
    /// when nothing matches; an empty `worker_tags` claims nothing.
    pub fn claim(
        &mut self,
        worker_tags: &[G],
        now_tick: u64,
        lease_ticks: u64,
    ) -> Option<(u64, &T)> {
        let index = self.entries.iter().position(|entry| {
            worker_tags.contains(&entry.required_tag)
                && entry
                    .lease_expires_at_tick
                    .is_none_or(|expiry_tick| now_tick >= expiry_tick)
        })?;
        let entry = &mut self.entries[index];
        entry.lease_expires_at_tick = Some(now_tick.saturating_add(lease_ticks));
        entry.claim_count = entry.claim_count.saturating_add(1);
        Some((entry.task_id, &entry.task))
    }

    /// Removes a task as completed and returns it, claimed or not.
    pub fn complete(&mut self, task_id: u64) -> Option<T> {
        let index = self
            .entries
            .iter()
            .position(|entry| entry.task_id == task_id)?;
        Some(self.entries.remove(index).task)
    }

    /// Clears a task's lease so it can be claimed again immediately.
    ///
    /// Returns `true` only when the task exists and held a lease.
    pub fn release(&mut self, task_id: u64) -> bool {
        match self
            .entries
            .iter_mut()
            .find(|entry| entry.task_id == task_id)
        {
            Some(entry) => entry.lease_expires_at_tick.take().is_some(),
            None => false,
        }
    }

    /// Returns how many tasks remain in the pool, claimed or not.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.entries.len()
    }

    /// Returns how many times a task has been claimed, if it is still pooled.
    #[must_use]
    pub fn claim_count(&self, task_id: u64) -> Option<usize> {
        self.entries
            .iter()
            .find(|entry| entry.task_id == task_id)
            .map(|entry| entry.claim_count)
    }
}

impl<G: Eq + Clone, T> Default for HumanTaskPool<G, T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offer_assigns_sequential_ids_from_one() {
        let mut pool: HumanTaskPool<&str, &str> = HumanTaskPool::new();
        assert_eq!(pool.offer("review", "a"), 1);
        assert_eq!(pool.offer("review", "b"), 2);
        assert_eq!(pool.pending_count(), 2);
        assert_eq!(pool.claim_count(1), Some(0));
    }

    #[test]
    fn claim_picks_oldest_task_with_matching_tag() {
        let mut pool = HumanTaskPool::new();
        pool.offer("translate", "first");
        pool.offer("review", "second");
        pool.offer("review", "third");
        assert_eq!(pool.claim(&["review"], 0, 10), Some((2, &"second")));
        assert_eq!(
            pool.claim(&["translate", "review"], 0, 10),
            Some((1, &"first"))
        );
    }

    #[test]
    fn claim_with_no_matching_or_empty_tags_claims_nothing() {
        let mut pool = HumanTaskPool::new();
        pool.offer("review", "a");
        let no_tags: [&str; 0] = [];
        assert_eq!(pool.claim(&no_tags, 0, 10), None);
        assert_eq!(pool.claim(&["translate"], 0, 10), None);
        assert_eq!(pool.claim_count(1), Some(0));
    }

    #[test]
    fn claimed_task_is_unavailable_until_lease_expires() {
        let mut pool = HumanTaskPool::new();
        pool.offer("review", "a");
        assert_eq!(pool.claim(&["review"], 10, 5), Some((1, &"a")));
        assert_eq!(pool.claim(&["review"], 14, 5), None);
        assert_eq!(pool.claim(&["review"], 15, 5), Some((1, &"a")));
        assert_eq!(pool.claim_count(1), Some(2));
    }

    #[test]
    fn zero_lease_is_immediately_reclaimable() {
        let mut pool = HumanTaskPool::new();
        pool.offer("review", "a");
        assert_eq!(pool.claim(&["review"], 3, 0), Some((1, &"a")));
        assert_eq!(pool.claim(&["review"], 3, 0), Some((1, &"a")));
        assert_eq!(pool.claim_count(1), Some(2));
    }

    #[test]
    fn complete_removes_task_and_returns_it() {
        let mut pool = HumanTaskPool::new();
        pool.offer("review", "a");
        pool.offer("review", "b");
        assert_eq!(pool.complete(1), Some("a"));
        assert_eq!(pool.complete(1), None);
        assert_eq!(pool.claim_count(1), None);
        assert_eq!(pool.pending_count(), 1);
        assert_eq!(pool.claim(&["review"], 0, 10), Some((2, &"b")));
    }

    #[test]
    fn release_unclaims_only_a_leased_task() {
        let mut pool = HumanTaskPool::new();
        pool.offer("review", "a");
        assert!(!pool.release(1));
        assert!(!pool.release(99));
        assert_eq!(pool.claim(&["review"], 0, 100), Some((1, &"a")));
        assert!(pool.release(1));
        assert_eq!(pool.claim(&["review"], 1, 100), Some((1, &"a")));
    }

    #[test]
    fn lease_expiry_saturates_at_maximum_tick() {
        let mut pool = HumanTaskPool::new();
        pool.offer("review", "a");
        assert_eq!(pool.claim(&["review"], u64::MAX - 1, 10), Some((1, &"a")));
        assert_eq!(pool.claim(&["review"], u64::MAX - 1, 10), None);
        assert_eq!(pool.claim(&["review"], u64::MAX, 10), Some((1, &"a")));
    }
}
