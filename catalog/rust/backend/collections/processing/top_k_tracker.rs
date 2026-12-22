//! Retain the k highest-scored items from a stream of offers.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::fmt;

/// Why a [`TopKTracker`] could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopKConfigError {
    /// Keeping the top zero items is not meaningful.
    ZeroCapacity,
}

impl fmt::Display for TopKConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("top-k capacity must be positive"),
        }
    }
}

impl std::error::Error for TopKConfigError {}

/// Outcome of one [`TopKTracker::offer`] call.
#[derive(Debug, PartialEq, Eq)]
pub enum OfferOutcome<T> {
    /// The item was kept and nothing was evicted.
    Kept,
    /// The item was kept; this lowest kept item was evicted.
    Displaced(T),
    /// The item did not make the cut and is handed back.
    Rejected(T),
}

#[derive(Debug)]
struct Entry<T> {
    score: u64,
    seq: u64,
    item: T,
}

impl<T> PartialEq for Entry<T> {
    fn eq(&self, other: &Self) -> bool {
        self.score == other.score && self.seq == other.seq
    }
}

impl<T> Eq for Entry<T> {}

impl<T> PartialOrd for Entry<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T> Ord for Entry<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        // Scores ascend; among equal scores the later offer sorts smaller,
        // so the Reverse heap top is the newest of the lowest scores.
        self.score
            .cmp(&other.score)
            .then_with(|| other.seq.cmp(&self.seq))
    }
}

/// Keeps the k highest scores offered so far; earlier offers win ties.
///
/// Items need no ordering of their own: ranking uses only the offered
/// score and a saturating offer sequence. When the tracker is full, a
/// new item displaces the lowest kept score only by beating it strictly,
/// so an equal-score latecomer is rejected. Among equally low kept
/// scores the most recent offer is the one displaced.
///
/// ```
/// use app_components::top_k_tracker::{OfferOutcome, TopKTracker};
/// let mut top = TopKTracker::new(2)?;
/// assert_eq!(top.offer("a", 10), OfferOutcome::Kept);
/// assert_eq!(top.offer("b", 30), OfferOutcome::Kept);
/// assert_eq!(top.offer("c", 20), OfferOutcome::Displaced("a"));
/// assert_eq!(top.top(), [(&"b", 30), (&"c", 20)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct TopKTracker<T> {
    capacity: usize,
    heap: BinaryHeap<Reverse<Entry<T>>>,
    next_seq: u64,
}

impl<T> TopKTracker<T> {
    /// Creates an empty tracker keeping the `k` highest scores.
    ///
    /// # Errors
    /// Returns [`TopKConfigError::ZeroCapacity`] when `k` is 0.
    pub fn new(k: usize) -> Result<Self, TopKConfigError> {
        if k == 0 {
            return Err(TopKConfigError::ZeroCapacity);
        }
        Ok(Self {
            capacity: k,
            heap: BinaryHeap::new(),
            next_seq: 0,
        })
    }

    /// Offers one item at `score`, keeping it only if it makes the top k.
    pub fn offer(&mut self, item: T, score: u64) -> OfferOutcome<T> {
        let entry = Entry {
            score,
            seq: self.next_seq,
            item,
        };
        self.next_seq = self.next_seq.saturating_add(1);
        if self.heap.len() < self.capacity {
            self.heap.push(Reverse(entry));
            return OfferOutcome::Kept;
        }
        let beats_lowest = self
            .heap
            .peek()
            .is_some_and(|Reverse(lowest)| score > lowest.score);
        if !beats_lowest {
            return OfferOutcome::Rejected(entry.item);
        }
        self.heap.push(Reverse(entry));
        match self.heap.pop() {
            Some(Reverse(evicted)) => OfferOutcome::Displaced(evicted.item),
            None => OfferOutcome::Kept,
        }
    }

    /// Lists kept items by descending score, ties in offer order.
    #[must_use]
    pub fn top(&self) -> Vec<(&T, u64)> {
        let mut entries: Vec<&Entry<T>> = self.heap.iter().map(|Reverse(entry)| entry).collect();
        entries.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| left.seq.cmp(&right.seq))
        });
        entries
            .into_iter()
            .map(|entry| (&entry.item, entry.score))
            .collect()
    }

    /// Returns how many items are currently kept.
    #[must_use]
    pub fn len(&self) -> usize {
        self.heap.len()
    }

    /// Returns whether no item has been kept yet.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.heap.is_empty()
    }

    /// Returns the lowest kept score once full; a new offer must beat it.
    #[must_use]
    pub fn threshold(&self) -> Option<u64> {
        if self.heap.len() < self.capacity {
            return None;
        }
        self.heap.peek().map(|Reverse(entry)| entry.score)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_capacity_is_rejected() {
        assert_eq!(
            TopKTracker::<u8>::new(0).map(|tracker| tracker.len()),
            Err(TopKConfigError::ZeroCapacity)
        );
        let tracker = TopKTracker::<u8>::new(1).expect("positive capacity");
        assert!(tracker.is_empty());
        assert_eq!(tracker.threshold(), None);
        assert_eq!(tracker.top(), [] as [(&u8, u64); 0]);
    }

    fn tracker(k: usize) -> TopKTracker<&'static str> {
        TopKTracker::new(k).expect("positive capacity")
    }

    #[test]
    fn keeps_the_highest_scores_in_descending_order() {
        let mut top = tracker(3);
        assert_eq!(top.offer("a", 10), OfferOutcome::Kept);
        assert_eq!(top.offer("b", 50), OfferOutcome::Kept);
        assert_eq!(top.offer("c", 30), OfferOutcome::Kept);
        assert_eq!(top.len(), 3);
        assert_eq!(top.threshold(), Some(10));
        assert_eq!(top.top(), [(&"b", 50), (&"c", 30), (&"a", 10)]);
    }

    #[test]
    fn higher_offer_displaces_the_lowest_kept_item() {
        let mut top = tracker(2);
        assert_eq!(top.offer("a", 10), OfferOutcome::Kept);
        assert_eq!(top.offer("b", 30), OfferOutcome::Kept);
        assert_eq!(top.offer("c", 20), OfferOutcome::Displaced("a"));
        assert_eq!(top.offer("d", 5), OfferOutcome::Rejected("d"));
        assert_eq!(top.top(), [(&"b", 30), (&"c", 20)]);
        assert_eq!(top.threshold(), Some(20));
    }

    #[test]
    fn equal_scores_keep_the_earlier_offer() {
        let mut top = tracker(2);
        assert_eq!(top.offer("first", 10), OfferOutcome::Kept);
        assert_eq!(top.offer("second", 10), OfferOutcome::Kept);
        assert_eq!(top.offer("third", 10), OfferOutcome::Rejected("third"));
        assert_eq!(top.top(), [(&"first", 10), (&"second", 10)]);
        // Beating the tied low score evicts the newer of the tied items.
        assert_eq!(top.offer("fourth", 11), OfferOutcome::Displaced("second"));
        assert_eq!(top.top(), [(&"fourth", 11), (&"first", 10)]);
    }

    #[test]
    fn single_slot_tracker_keeps_only_the_best() {
        let mut top = tracker(1);
        assert_eq!(top.offer("a", 7), OfferOutcome::Kept);
        assert_eq!(top.threshold(), Some(7));
        assert_eq!(top.offer("b", 7), OfferOutcome::Rejected("b"));
        assert_eq!(top.offer("c", 8), OfferOutcome::Displaced("a"));
        assert_eq!(top.top(), [(&"c", 8)]);
        assert_eq!(top.len(), 1);
    }

    #[test]
    fn threshold_is_none_until_the_tracker_fills() {
        let mut top = tracker(3);
        assert_eq!(top.threshold(), None);
        assert_eq!(top.offer("a", 1), OfferOutcome::Kept);
        assert_eq!(top.threshold(), None);
        assert_eq!(top.offer("b", 2), OfferOutcome::Kept);
        assert_eq!(top.offer("c", 3), OfferOutcome::Kept);
        assert_eq!(top.threshold(), Some(1));
        assert!(!top.is_empty());
    }
}
