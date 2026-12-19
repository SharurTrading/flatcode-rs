//! Admit repeated references using a bounded history of distinct keys.
use std::collections::VecDeque;
use std::num::NonZeroUsize;

/// A bounded FIFO of first observations. A second observation removes its
/// marker and returns permission to admit the key.
#[derive(Debug)]
pub struct CacheAdmissionHistory<K> {
    capacity: NonZeroUsize,
    seen: VecDeque<K>,
}
impl<K: Eq> CacheAdmissionHistory<K> {
    /// Creates an empty history.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            seen: VecDeque::new(),
        }
    }
    /// Returns true for a repeated observation retained in the history.
    pub fn observe(&mut self, key: K) -> bool {
        if let Some(index) = self.seen.iter().position(|seen| *seen == key) {
            self.seen.remove(index);
            return true;
        }
        if self.seen.len() == self.capacity.get() {
            self.seen.pop_front();
        }
        self.seen.push_back(key);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn second_observation_admits_and_resets_marker() {
        let mut history = CacheAdmissionHistory::new(NonZeroUsize::MIN);
        assert!(!history.observe("a"));
        assert!(history.observe("a"));
        assert!(!history.observe("a"));
    }
    #[test]
    fn single_slot_evicts_old_observation() {
        let mut history = CacheAdmissionHistory::new(NonZeroUsize::MIN);
        assert!(!history.observe("a"));
        assert!(!history.observe("b"));
        assert!(!history.observe("a"));
        assert!(history.observe("a"));
    }
    #[test]
    fn admission_removes_only_matching_marker() {
        let mut history = CacheAdmissionHistory::new(NonZeroUsize::new(2).expect("positive"));
        assert!(!history.observe("a"));
        assert!(!history.observe("b"));
        assert!(history.observe("a"));
        assert!(history.observe("b"));
    }
}
