//! A two-segment LRU cache where a second touch earns protection.

use crate::lru_cache::{InsertOutcome, LruCache};

pub use crate::lru_cache::ZeroCapacity;

/// Which segment of a [`SegmentedLru`] holds a key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Segment {
    /// Seen once so far; first to be evicted.
    Probation,
    /// Seen again after entry; evicted only back into probation.
    Protected,
}

/// An LRU cache split into probation and protected segments.
///
/// New keys enter probation, so a scan of one-hit wonders churns there
/// without displacing proven entries. Reading a probation entry
/// promotes it to protected; when promotion overflows protected, its
/// least recently used entry demotes back to probation as the most
/// recent entry there, which in turn may evict probation's least
/// recently used entry out of the cache entirely. Updating an existing
/// key keeps it in its segment. Segment queries go through the
/// underlying caches' removal path, so [`SegmentedLru::segment_of`]
/// refreshes the key's recency inside its segment.
///
/// ```
/// use app_components::segmented_lru::{Segment, SegmentedLru};
/// let mut cache = SegmentedLru::new(2, 2)?;
/// cache.insert("a", 1);
/// cache.insert("b", 2);
/// assert_eq!(cache.segment_of(&"a"), Some(Segment::Probation));
/// assert_eq!(cache.get(&"a"), Some(&1));
/// assert_eq!(cache.segment_of(&"a"), Some(Segment::Protected));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct SegmentedLru<K: Eq + Clone, V> {
    probation: LruCache<K, V>,
    protected: LruCache<K, V>,
}

impl<K: Eq + Clone, V> SegmentedLru<K, V> {
    /// Creates a cache with the given per-segment entry limits.
    ///
    /// # Errors
    /// Returns [`ZeroCapacity`] when either capacity is zero.
    pub fn new(probation_capacity: usize, protected_capacity: usize) -> Result<Self, ZeroCapacity> {
        Ok(Self {
            probation: LruCache::new(probation_capacity)?,
            protected: LruCache::new(protected_capacity)?,
        })
    }

    /// Looks up `key`, promoting a probation hit into protected.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        if self.protected.get(key).is_some() {
            return self.protected.get(key);
        }
        let value = self.probation.remove(key)?;
        self.promote(key.clone(), value);
        self.protected.get(key)
    }

    /// Inserts or updates a key; new keys enter probation.
    ///
    /// Returns the entry pushed out of the cache entirely, if any.
    /// Updating an existing key evicts nothing and returns `None`.
    pub fn insert(&mut self, key: K, value: V) -> Option<(K, V)> {
        if self.protected.remove(&key).is_some() {
            self.protected.insert(key, value);
            return None;
        }
        match self.probation.insert(key, value) {
            InsertOutcome::Evicted(evicted_key, evicted_value) => {
                Some((evicted_key, evicted_value))
            }
            InsertOutcome::Inserted | InsertOutcome::Replaced(_) => None,
        }
    }

    /// Returns the segment holding `key`, refreshing its recency there.
    #[must_use]
    pub fn segment_of(&mut self, key: &K) -> Option<Segment> {
        if let Some(value) = self.protected.remove(key) {
            self.protected.insert(key.clone(), value);
            return Some(Segment::Protected);
        }
        if let Some(value) = self.probation.remove(key) {
            self.probation.insert(key.clone(), value);
            return Some(Segment::Probation);
        }
        None
    }

    /// Returns the total number of cached entries across both segments.
    #[must_use]
    pub fn len(&self) -> usize {
        self.probation.len().saturating_add(self.protected.len())
    }

    /// Returns whether both segments are empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.probation.is_empty() && self.protected.is_empty()
    }

    /// Returns how many entries sit in the probation segment.
    #[must_use]
    pub fn probation_len(&self) -> usize {
        self.probation.len()
    }

    /// Returns how many entries sit in the protected segment.
    #[must_use]
    pub fn protected_len(&self) -> usize {
        self.protected.len()
    }

    fn promote(&mut self, key: K, value: V) {
        if let InsertOutcome::Evicted(demoted_key, demoted_value) =
            self.protected.insert(key, value)
        {
            self.probation.insert(demoted_key, demoted_value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_segment_capacity_is_rejected() {
        assert_eq!(
            SegmentedLru::<&str, u64>::new(0, 1).err(),
            Some(ZeroCapacity)
        );
        assert_eq!(
            SegmentedLru::<&str, u64>::new(1, 0).err(),
            Some(ZeroCapacity)
        );
    }

    #[test]
    fn new_keys_enter_probation_and_reads_promote_them() -> Result<(), Box<dyn std::error::Error>> {
        let mut cache = SegmentedLru::new(2, 2)?;
        assert!(cache.is_empty());
        assert_eq!(cache.insert("a", 1), None);
        assert_eq!(cache.segment_of(&"a"), Some(Segment::Probation));
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.segment_of(&"a"), Some(Segment::Protected));
        assert_eq!(cache.probation_len(), 0);
        assert_eq!(cache.protected_len(), 1);
        assert_eq!(cache.len(), 1);
        Ok(())
    }

    #[test]
    fn promotion_overflow_demotes_the_protected_lru_to_probation()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut cache = SegmentedLru::new(2, 1)?;
        cache.insert("a", 1);
        cache.insert("b", 2);
        assert_eq!(cache.get(&"a"), Some(&1));
        assert_eq!(cache.get(&"b"), Some(&2));
        assert_eq!(cache.segment_of(&"b"), Some(Segment::Protected));
        assert_eq!(cache.segment_of(&"a"), Some(Segment::Probation));
        assert_eq!(cache.get(&"missing"), None);
        Ok(())
    }

    #[test]
    fn one_hit_wonders_churn_probation_without_touching_protected()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut cache = SegmentedLru::new(1, 1)?;
        cache.insert("hot", 9);
        assert_eq!(cache.get(&"hot"), Some(&9));
        assert_eq!(cache.insert("scan-1", 1), None);
        assert_eq!(cache.insert("scan-2", 2), Some(("scan-1", 1)));
        assert_eq!(cache.segment_of(&"hot"), Some(Segment::Protected));
        assert_eq!(cache.get(&"hot"), Some(&9));
        assert_eq!(cache.len(), 2);
        Ok(())
    }

    #[test]
    fn updating_a_key_keeps_its_segment_and_evicts_nothing()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut cache = SegmentedLru::new(1, 1)?;
        cache.insert("a", 1);
        assert_eq!(cache.insert("a", 10), None);
        assert_eq!(cache.segment_of(&"a"), Some(Segment::Probation));
        assert_eq!(cache.get(&"a"), Some(&10));
        assert_eq!(cache.insert("a", 11), None);
        assert_eq!(cache.segment_of(&"a"), Some(Segment::Protected));
        assert_eq!(cache.get(&"a"), Some(&11));
        assert_eq!(cache.len(), 1);
        Ok(())
    }

    #[test]
    fn demotion_can_evict_probations_lru_out_entirely() -> Result<(), Box<dyn std::error::Error>> {
        let mut cache = SegmentedLru::new(1, 1)?;
        cache.insert("a", 1);
        assert_eq!(cache.get(&"a"), Some(&1));
        cache.insert("b", 2);
        // Promoting b demotes a into a full probation, evicting nothing
        // older than a itself: b left probation, so a fits there.
        assert_eq!(cache.get(&"b"), Some(&2));
        assert_eq!(cache.segment_of(&"a"), Some(Segment::Probation));
        // A fresh key now evicts a, the probation LRU, out entirely.
        assert_eq!(cache.insert("c", 3), Some(("a", 1)));
        assert_eq!(cache.segment_of(&"a"), None);
        assert_eq!(cache.get(&"a"), None);
        Ok(())
    }
}
