//! Deficit round-robin selection across weighted queues.
//!
//! Where a plain fair queue rotates one item per queue regardless of
//! size, deficit round robin credits each queue `quantum * weight` units
//! per visit and charges the head item's cost, so queues share capacity
//! in proportion to their weights even when item costs differ.
//!
//! ```
//! use app_components::quota_scheduler::DrrScheduler;
//!
//! let mut scheduler = DrrScheduler::new(10)?;
//! assert_eq!(scheduler.register("a", 1), Ok(()));
//! assert_eq!(scheduler.register("b", 1), Ok(()));
//! let always_one = |_key: &&str| 1_usize;
//! let cost_ten = |_key: &&str| 10_u64;
//! assert_eq!(scheduler.next(&always_one, &cost_ten), Some("a"));
//! assert_eq!(scheduler.next(&always_one, &cost_ten), Some("b"));
//! assert_eq!(scheduler.next(&always_one, &cost_ten), Some("a"));
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

use std::fmt;

/// A scheduler quantum must credit at least one unit per visit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroQuantum;

impl fmt::Display for ZeroQuantum {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("quantum must be positive")
    }
}

impl std::error::Error for ZeroQuantum {}

/// Per-queue bookkeeping in registration order.
#[derive(Debug)]
struct QueueState<K> {
    key: K,
    weight: u32,
    deficit: u64,
}

/// Deficit round robin over caller-owned queues.
///
/// Each visit credits a queue `quantum * weight` (saturating); serving an
/// item charges its head cost against the deficit. `next` serves exactly
/// one item per call, carrying the current visit across calls: the
/// visited queue keeps serving while its head fits its deficit, then the
/// visit moves on in registration order. A queue found empty loses its
/// deficit (it resets to zero), the classic rule that stops idle queues
/// from banking unbounded credit. A head item too expensive for one
/// visit's credit is not stuck: the deficit keeps accumulating on later
/// visits until it fits, so choose a quantum comparable to the largest
/// head cost to bound how many visits one item may take.
#[derive(Debug)]
pub struct DrrScheduler<K: Eq + Clone> {
    quantum: u64,
    queues: Vec<QueueState<K>>,
    cursor: usize,
    visit_open: bool,
}

impl<K: Eq + Clone> DrrScheduler<K> {
    /// Creates a scheduler crediting `quantum * weight` units per visit.
    ///
    /// # Errors
    /// Returns [`ZeroQuantum`] if `quantum` is zero.
    pub fn new(quantum: u64) -> Result<Self, ZeroQuantum> {
        if quantum == 0 {
            return Err(ZeroQuantum);
        }
        Ok(Self {
            quantum,
            queues: Vec::new(),
            cursor: 0,
            visit_open: false,
        })
    }

    /// Registers `key` with a positive `weight`, in visit order.
    ///
    /// Registration order is the round-robin order. New queues start
    /// with a zero deficit and are first credited when first visited.
    ///
    /// # Errors
    /// Returns the key unchanged if `weight` is zero or the key is
    /// already registered.
    pub fn register(&mut self, key: K, weight: u32) -> Result<(), K> {
        if weight == 0 || self.queues.iter().any(|queue| queue.key == key) {
            return Err(key);
        }
        self.queues.push(QueueState {
            key,
            weight,
            deficit: 0,
        });
        Ok(())
    }

    /// Chooses the queue whose next item should be served.
    ///
    /// `queue_len` reports how many items a queue currently holds and
    /// `item_cost` the cost of its head item; `item_cost` is only called
    /// for non-empty queues. Both must answer consistently within one
    /// call (the caller serves the returned queue's head between calls).
    /// A zero head cost is always affordable and charges nothing.
    ///
    /// Returns `None` only when every registered queue is empty (or none
    /// are registered). Serving is otherwise guaranteed: deficits of
    /// non-empty queues grow on every visit until the head fits.
    pub fn next(
        &mut self,
        queue_len: &impl Fn(&K) -> usize,
        item_cost: &impl Fn(&K) -> u64,
    ) -> Option<K> {
        if self.queues.is_empty() {
            return None;
        }
        let mut consecutive_empty = 0_usize;
        loop {
            let index = self.cursor;
            let key = self.queues.get(index)?.key.clone();
            if queue_len(&key) == 0 {
                if let Some(queue) = self.queues.get_mut(index) {
                    queue.deficit = 0;
                }
                self.advance();
                consecutive_empty = consecutive_empty.saturating_add(1);
                if consecutive_empty >= self.queues.len() {
                    return None;
                }
                continue;
            }
            consecutive_empty = 0;
            if !self.visit_open {
                if let Some(queue) = self.queues.get_mut(index) {
                    let credit = self.quantum.saturating_mul(u64::from(queue.weight));
                    queue.deficit = queue.deficit.saturating_add(credit);
                }
                self.visit_open = true;
            }
            let cost = item_cost(&key);
            let queue = self.queues.get_mut(index)?;
            if cost <= queue.deficit {
                queue.deficit = queue.deficit.saturating_sub(cost);
                return Some(key);
            }
            self.advance();
        }
    }

    /// Returns the current deficit credit of a registered queue.
    #[must_use]
    pub fn deficit(&self, key: &K) -> Option<u64> {
        self.queues
            .iter()
            .find(|queue| &queue.key == key)
            .map(|queue| queue.deficit)
    }

    /// Returns whether `key` is registered.
    #[must_use]
    pub fn is_registered(&self, key: &K) -> bool {
        self.deficit(key).is_some()
    }

    /// Returns how many queues are registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.queues.len()
    }

    /// Returns whether no queues are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.queues.is_empty()
    }

    /// Ends the current visit and moves to the next queue in order.
    fn advance(&mut self) {
        self.visit_open = false;
        self.cursor = self.cursor.saturating_add(1);
        if self.cursor >= self.queues.len() {
            self.cursor = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::{HashMap, VecDeque};

    #[test]
    fn rejects_zero_quantum_zero_weight_and_duplicates() {
        assert!(matches!(DrrScheduler::<&str>::new(0), Err(ZeroQuantum)));
        let mut scheduler = scheduler(10);
        assert!(scheduler.is_empty());
        assert_eq!(scheduler.register("a", 0), Err("a"));
        assert!(!scheduler.is_registered(&"a"));
        scheduler.register("a", 1).expect("first registration");
        assert_eq!(scheduler.register("a", 3), Err("a"));
        assert_eq!(scheduler.len(), 1);
        assert_eq!(scheduler.deficit(&"a"), Some(0));
        assert_eq!(scheduler.deficit(&"missing"), None);
    }

    #[test]
    fn no_queues_or_all_empty_serves_nothing() {
        let mut scheduler = scheduler(10);
        let empty = Queues::default();
        assert_eq!(
            scheduler.next(&|key| empty.len(key), &|key| empty.head_cost(key)),
            None
        );
        scheduler.register("a", 1).expect("registration");
        scheduler.register("b", 1).expect("registration");
        assert_eq!(
            scheduler.next(&|key| empty.len(key), &|key| empty.head_cost(key)),
            None
        );
    }

    #[test]
    fn equal_weights_and_costs_alternate_fairly() {
        let mut scheduler = scheduler(10);
        scheduler.register("a", 1).expect("registration");
        scheduler.register("b", 1).expect("registration");
        let mut queues = Queues::default();
        queues.fill("a", &[10, 10, 10]);
        queues.fill("b", &[10, 10, 10]);
        assert_eq!(
            queues.drain(&mut scheduler),
            vec!["a", "b", "a", "b", "a", "b"]
        );
    }

    #[test]
    fn double_weight_serves_twice_as_many_items_per_round() {
        let mut scheduler = scheduler(10);
        scheduler.register("a", 2).expect("registration");
        scheduler.register("b", 1).expect("registration");
        let mut queues = Queues::default();
        queues.fill("a", &[10, 10, 10, 10]);
        queues.fill("b", &[10, 10]);
        assert_eq!(
            queues.drain(&mut scheduler),
            vec!["a", "a", "b", "a", "a", "b"]
        );
    }

    #[test]
    fn cheaper_items_serve_several_times_within_one_visit() {
        let mut scheduler = scheduler(10);
        scheduler.register("a", 1).expect("registration");
        scheduler.register("b", 1).expect("registration");
        let mut queues = Queues::default();
        queues.fill("a", &[4, 4, 4]);
        queues.fill("b", &[10]);
        // a is credited 10: serves 4 + 4, then its remaining deficit 2
        // cannot cover the next 4, so b serves before a's next visit.
        assert_eq!(queues.drain(&mut scheduler), vec!["a", "a", "b", "a"]);
        assert_eq!(scheduler.deficit(&"b"), Some(0));
    }

    #[test]
    fn expensive_head_accumulates_deficit_across_visits() {
        let mut scheduler = scheduler(10);
        scheduler.register("a", 1).expect("registration");
        let mut queues = Queues::default();
        queues.fill("a", &[25]);
        assert_eq!(
            scheduler.next(&|key| queues.len(key), &|key| queues.head_cost(key)),
            Some("a")
        );
        if let Some(queue) = queues.items.get_mut("a") {
            queue.pop_front();
        }
        // Three visits credit 30 in total; serving charges 25 of them,
        // and the leftover resets once the queue is found empty.
        assert_eq!(scheduler.deficit(&"a"), Some(5));
        assert_eq!(
            scheduler.next(&|key| queues.len(key), &|key| queues.head_cost(key)),
            None
        );
        assert_eq!(scheduler.deficit(&"a"), Some(0));
    }

    #[test]
    fn empty_queue_loses_its_banked_deficit() {
        let mut scheduler = scheduler(10);
        scheduler.register("a", 1).expect("registration");
        scheduler.register("b", 1).expect("registration");
        let mut queues = Queues::default();
        queues.fill("a", &[4]);
        queues.fill("b", &[10, 10]);
        assert_eq!(
            scheduler.next(&|key| queues.len(key), &|key| queues.head_cost(key)),
            Some("a")
        );
        if let Some(queue) = queues.items.get_mut("a") {
            queue.pop_front();
        }
        assert_eq!(scheduler.deficit(&"a"), Some(6));
        // Serving b first passes over the now-empty a, resetting it.
        assert_eq!(queues.drain(&mut scheduler), vec!["b", "b"]);
        assert_eq!(scheduler.deficit(&"a"), Some(0));
    }

    #[test]
    fn served_cost_totals_follow_the_weights() {
        let mut scheduler = scheduler(100);
        scheduler.register("a", 3).expect("registration");
        scheduler.register("b", 1).expect("registration");
        let mut queues = Queues::default();
        queues.fill("a", &[10; 60]);
        queues.fill("b", &[10; 20]);
        let served = queues.drain(&mut scheduler);
        let a_served = served.iter().filter(|key| **key == "a").count();
        let b_served = served.iter().filter(|key| **key == "b").count();
        assert_eq!(a_served, 60);
        assert_eq!(b_served, 20);
        // Within the stretch where both queues have work the split is
        // 3:1, so b's 20 items are done once 80 items are served and a's
        // remaining tail runs alone.
        let first_eighty_a = served.iter().take(80).filter(|key| **key == "a").count();
        assert_eq!(first_eighty_a, 60);
    }

    /// Caller-owned queues of item costs, served head-first.
    #[derive(Default)]
    struct Queues {
        items: HashMap<&'static str, VecDeque<u64>>,
    }

    impl Queues {
        fn fill(&mut self, key: &'static str, costs: &[u64]) {
            self.items.insert(key, costs.iter().copied().collect());
        }

        fn len(&self, key: &&str) -> usize {
            self.items.get(key).map_or(0, VecDeque::len)
        }

        fn head_cost(&self, key: &&str) -> u64 {
            self.items
                .get(key)
                .and_then(VecDeque::front)
                .copied()
                .unwrap_or(0)
        }

        /// Serves items through the scheduler until it returns `None`.
        fn drain(&mut self, scheduler: &mut DrrScheduler<&'static str>) -> Vec<&'static str> {
            let mut served = Vec::new();
            while let Some(key) = scheduler.next(&|key| self.len(key), &|key| self.head_cost(key)) {
                if let Some(queue) = self.items.get_mut(key) {
                    queue.pop_front();
                }
                served.push(key);
            }
            served
        }
    }

    fn scheduler(quantum: u64) -> DrrScheduler<&'static str> {
        DrrScheduler::new(quantum).expect("positive quantum")
    }
}
