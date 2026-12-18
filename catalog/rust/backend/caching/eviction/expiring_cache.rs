//! An entry-bounded cache with per-entry lifetimes and FIFO eviction.

use std::borrow::Borrow;
use std::collections::VecDeque;
use std::fmt;

/// A cache must have positive capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("cache capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// The supplied timestamp precedes the last observed time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockMovedBackward;

impl fmt::Display for ClockMovedBackward {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("cache clock moved backward")
    }
}

impl std::error::Error for ClockMovedBackward {}

/// A rejected insertion, retaining the supplied key and value.
#[derive(Debug, PartialEq, Eq)]
pub enum InsertError<K, V> {
    /// The entry lifetime must be positive.
    ZeroTtl(K, V),
    /// The supplied timestamp precedes the last observed time.
    ClockMovedBackward(K, V),
}

impl<K, V> InsertError<K, V> {
    /// Recovers the rejected key and value.
    pub fn into_entry(self) -> (K, V) {
        match self {
            Self::ZeroTtl(key, value) | Self::ClockMovedBackward(key, value) => (key, value),
        }
    }
}

impl<K, V> fmt::Display for InsertError<K, V> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroTtl(..) => formatter.write_str("cache lifetime must be positive"),
            Self::ClockMovedBackward(..) => formatter.write_str("cache clock moved backward"),
        }
    }
}

impl<K: fmt::Debug, V: fmt::Debug> std::error::Error for InsertError<K, V> {}

/// The outcome of inserting a live entry, after pruning expired entries.
#[derive(Debug, PartialEq, Eq)]
pub enum InsertOutcome<K, V> {
    /// A new entry filled an available slot.
    Inserted,
    /// A live entry for the same key was replaced.
    Replaced(V),
    /// The oldest live entry was evicted to admit a new key.
    Evicted(K, V),
}

#[derive(Debug)]
struct Entry<K, V> {
    key: K,
    value: V,
    inserted_at: u64,
    ttl_ticks: u64,
}

/// A small in-memory cache whose lifetime starts at each insertion.
///
/// Timed operations prune entries at or beyond their lifetime before looking
/// up keys or admitting new entries. Inserting a new key at capacity evicts
/// the oldest live insertion, and replacing an entry makes it newest. Lookups
/// never refresh lifetimes or affect eviction order. Expired entries are
/// dropped without being returned. Keys must obey their `Eq` and `Borrow`
/// contracts. Each timed operation uses the same monotonic clock
/// and tick unit. Storage is bounded by entry count; operations scan the collection.
///
/// Use `insert` to write a value and `get` at a later timestamp to read it
/// only while its configured lifetime remains.
#[derive(Debug)]
pub struct ExpiringCache<K, V> {
    capacity: usize,
    entries: VecDeque<Entry<K, V>>,
    last_observed_tick: Option<u64>,
}

impl<K: Eq, V> ExpiringCache<K, V> {
    /// Creates an empty cache with a positive entry limit.
    ///
    /// # Errors
    /// Returns an error if capacity is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            entries: VecDeque::new(),
            last_observed_tick: None,
        })
    }

    /// Inserts a value for the specified lifetime in ticks.
    ///
    /// A live replacement retains the original equivalent key and returns
    /// its previous value. Capacity eviction is reported only for live entries.
    ///
    /// # Errors
    /// A zero lifetime or regressing timestamp rejects the supplied key and
    /// value without changing state.
    pub fn insert(
        &mut self,
        key: K,
        value: V,
        ttl_ticks: u64,
        now_tick: u64,
    ) -> Result<InsertOutcome<K, V>, InsertError<K, V>> {
        if ttl_ticks == 0 {
            return Err(InsertError::ZeroTtl(key, value));
        }
        if self.prune(now_tick).is_err() {
            return Err(InsertError::ClockMovedBackward(key, value));
        }
        if let Some(previous) = self
            .entries
            .iter()
            .position(|entry| entry.key == key)
            .and_then(|index| self.entries.remove(index))
        {
            self.entries.push_back(Entry {
                key: previous.key,
                value,
                inserted_at: now_tick,
                ttl_ticks,
            });
            return Ok(InsertOutcome::Replaced(previous.value));
        }
        let evicted = if self.entries.len() == self.capacity {
            self.entries.pop_front()
        } else {
            None
        };
        self.entries.push_back(Entry {
            key,
            value,
            inserted_at: now_tick,
            ttl_ticks,
        });
        Ok(evicted.map_or(InsertOutcome::Inserted, |entry| {
            InsertOutcome::Evicted(entry.key, entry.value)
        }))
    }

    /// Prunes expired entries and looks up a live value.
    ///
    /// # Errors
    /// Returns an error without changing state if time regresses.
    pub fn get<Q: Eq + ?Sized>(
        &mut self,
        key: &Q,
        now_tick: u64,
    ) -> Result<Option<&V>, ClockMovedBackward>
    where
        K: Borrow<Q>,
    {
        self.prune(now_tick)?;
        Ok(self
            .entries
            .iter()
            .find(|entry| entry.key.borrow() == key)
            .map(|entry| &entry.value))
    }

    /// Removes expired entries and returns the count removed.
    ///
    /// # Errors
    /// Returns an error without changing state if time regresses.
    pub fn prune(&mut self, now_tick: u64) -> Result<usize, ClockMovedBackward> {
        if self
            .last_observed_tick
            .is_some_and(|last_tick| now_tick < last_tick)
        {
            return Err(ClockMovedBackward);
        }
        self.last_observed_tick = Some(now_tick);
        let before = self.entries.len();
        self.entries
            .retain(|entry| now_tick.saturating_sub(entry.inserted_at) < entry.ttl_ticks);
        Ok(before.saturating_sub(self.entries.len()))
    }

    /// Returns the number of entries at the last observed timestamp.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether there were no entries at the last observed timestamp.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(
            ExpiringCache::<String, u32>::new(0),
            Err(ZeroCapacity)
        ));
    }

    #[test]
    fn expires_entries_at_deadline_and_allows_reinsertion() {
        let mut cache = ExpiringCache::new(2).expect("positive cache capacity");
        assert!(cache.is_empty());
        assert_eq!(
            cache.insert(String::from("long-lived"), 1, 20, 0),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(
            cache.insert(String::from("short-lived"), 2, 5, 0),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get("short-lived", 4), Ok(Some(&2)));
        assert_eq!(cache.get("short-lived", 5), Ok(None));
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.get("long-lived", 4), Err(ClockMovedBackward));
        assert_eq!(
            cache.insert(String::from("short-lived"), 3, 30, 5),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(cache.get("long-lived", 6), Ok(Some(&1)));
    }

    #[test]
    fn eviction_uses_insertion_order_and_replacement_makes_entry_newest() {
        let mut cache = ExpiringCache::new(2).expect("positive cache capacity");
        assert_eq!(
            cache.insert(String::from("oldest"), 1, 20, 0),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(
            cache.insert(String::from("replaced"), 3, 30, 5),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(cache.get("oldest", 6), Ok(Some(&1)));
        assert_eq!(
            cache.insert(String::from("third"), 4, 30, 6),
            Ok(InsertOutcome::Evicted(String::from("oldest"), 1))
        );
        assert_eq!(cache.get("oldest", 6), Ok(None));
        assert_eq!(
            cache.insert(String::from("replaced"), 5, 5, 6),
            Ok(InsertOutcome::Replaced(3))
        );
        assert_eq!(
            cache.insert(String::from("fourth"), 6, 4, 6),
            Ok(InsertOutcome::Evicted(String::from("third"), 4))
        );
        assert_eq!(cache.get("replaced", 6), Ok(Some(&5)));
    }

    #[test]
    fn rejected_insert_preserves_entries_and_clock_then_prune_reclaims_capacity() {
        let mut cache = ExpiringCache::new(2).expect("positive cache capacity");
        assert_eq!(
            cache.insert(String::from("expires-later"), 5, 5, 6),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(
            cache.insert(String::from("expires-sooner"), 6, 4, 6),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(
            cache.insert(String::from("rejected"), 7, 1, 5),
            Err(InsertError::ClockMovedBackward(String::from("rejected"), 7))
        );
        let rejected = cache
            .insert(String::from("rejected"), 7, 0, 100)
            .expect_err("zero lifetime");
        assert!(matches!(&rejected, InsertError::ZeroTtl(..)));
        assert_eq!(rejected.into_entry(), (String::from("rejected"), 7));
        assert_eq!(cache.len(), 2);

        assert_eq!(cache.prune(10), Ok(1));
        assert_eq!(cache.prune(9), Err(ClockMovedBackward));
        assert_eq!(
            cache.insert(String::from("rejected"), 7, 1, 11),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(cache.get("expires-later", 11), Ok(None));
        assert_eq!(cache.prune(12), Ok(1));
        assert!(cache.is_empty());
    }

    #[test]
    fn expiration_and_eviction_handle_maximum_timestamp() {
        let mut single = ExpiringCache::new(1).expect("positive cache capacity");
        assert_eq!(
            single.insert(1, 10, u64::MAX, 0),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(single.get(&1, u64::MAX), Ok(None));
        assert_eq!(
            single.insert(1, 11, 1, u64::MAX),
            Ok(InsertOutcome::Inserted)
        );
        assert_eq!(single.get(&1, u64::MAX), Ok(Some(&11)));
        assert_eq!(
            single.insert(2, 20, 1, u64::MAX),
            Ok(InsertOutcome::Evicted(1, 11))
        );
        assert_eq!(single.len(), 1);
    }
}
