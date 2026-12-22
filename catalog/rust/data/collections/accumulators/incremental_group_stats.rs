//! Retractable keyed group aggregator maintaining exact count, sum, min and max.
//!
//! ```rust
//! use app_components::incremental_group_stats::IncrementalGroupStats;
//!
//! let mut stats = IncrementalGroupStats::default();
//! stats.replace(1, "north", 40);
//! stats.replace(2, "north", 10);
//! stats.replace(1, "south", 25); // moves item 1 cleanly out of "north"
//!
//! assert_eq!(
//!     stats.group(&"north"),
//!     Some(app_components::incremental_group_stats::GroupSummary {
//!         count: 1,
//!         sum: 10,
//!         min: 10,
//!         max: 10
//!     })
//! );
//! assert_eq!(
//!     stats.group(&"south"),
//!     Some(app_components::incremental_group_stats::GroupSummary {
//!         count: 1,
//!         sum: 25,
//!         min: 25,
//!         max: 25
//!     })
//! );
//! ```

use std::collections::{BTreeMap, btree_map::Entry};

/// Exact summary snapshot for a non-empty group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupSummary {
    /// Number of live records in the group.
    pub count: usize,
    /// Exact widened signed sum (`i128`) of all live values in the group.
    pub sum: i128,
    /// Minimum live value in the group.
    pub min: i64,
    /// Maximum live value in the group.
    pub max: i64,
}

#[derive(Clone, Debug, Default)]
struct GroupBucket {
    sum: i128,
    count: usize,
    values: BTreeMap<i64, usize>,
}

impl GroupBucket {
    fn insert(&mut self, value: i64) {
        self.sum = self.sum.saturating_add(i128::from(value));
        self.count = self.count.saturating_add(1);
        let mult = self.values.entry(value).or_insert(0);
        *mult = mult.saturating_add(1);
    }

    fn remove(&mut self, value: i64) {
        self.sum = self.sum.saturating_sub(i128::from(value));
        self.count = self.count.saturating_sub(1);
        if let Entry::Occupied(mut occupied) = self.values.entry(value) {
            if *occupied.get() <= 1 {
                occupied.remove();
            } else {
                *occupied.get_mut() = occupied.get().saturating_sub(1);
            }
        }
    }

    fn summary(&self) -> Option<GroupSummary> {
        let (&min, _) = self.values.first_key_value()?;
        let (&max, _) = self.values.last_key_value()?;
        Some(GroupSummary {
            count: self.count,
            sum: self.sum,
            min,
            max,
        })
    }
}

/// Maintains exact per-group `count`, `sum`, `min` and `max` across arbitrary
/// record inserts, value updates, group reassignments and removals.
#[derive(Clone, Debug)]
pub struct IncrementalGroupStats<G> {
    items: BTreeMap<u64, (G, i64)>,
    groups: BTreeMap<G, GroupBucket>,
}

impl<G: Ord> Default for IncrementalGroupStats<G> {
    fn default() -> Self {
        Self {
            items: BTreeMap::new(),
            groups: BTreeMap::new(),
        }
    }
}

impl<G: Ord + Clone> IncrementalGroupStats<G> {
    /// Inserts or replaces record `id`, retracting any previous group/value
    /// cleanly so aggregates never retain stale contributions.
    pub fn replace(&mut self, id: u64, group: G, value: i64) -> Option<(G, i64)> {
        let previous = self.remove(id);
        if let Some(bucket) = self.groups.get_mut(&group) {
            bucket.insert(value);
        } else {
            let mut bucket = GroupBucket::default();
            bucket.insert(value);
            self.groups.insert(group.clone(), bucket);
        }
        self.items.insert(id, (group, value));
        previous
    }

    /// Removes record `id` and prunes its group when empty.
    pub fn remove(&mut self, id: u64) -> Option<(G, i64)> {
        let (group, value) = self.items.remove(&id)?;
        if let Entry::Occupied(mut occupied) = self.groups.entry(group.clone()) {
            occupied.get_mut().remove(value);
            if occupied.get().count == 0 {
                occupied.remove();
            }
        }
        Some((group, value))
    }

    /// Returns the exact summary for `group`, or `None` if it has no live items.
    #[must_use]
    pub fn group(&self, group: &G) -> Option<GroupSummary> {
        self.groups.get(group).and_then(GroupBucket::summary)
    }

    /// Returns all active group summaries in ascending group key order.
    #[must_use]
    pub fn summaries(&self) -> BTreeMap<G, GroupSummary> {
        self.groups
            .iter()
            .filter_map(|(k, b)| b.summary().map(|s| (k.clone(), s)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn updates_extrema_sums_and_summaries_across_retraction_and_moves() {
        let mut stats = IncrementalGroupStats::default();
        assert_eq!(stats.remove(42), None);
        assert_eq!(stats.replace(1, "a", 100), None);
        assert_eq!(stats.replace(1, "a", 120), Some(("a", 100)));
        stats.replace(2, "a", -20);
        stats.replace(3, "a", 120);
        assert_eq!(
            stats.group(&"a"),
            Some(GroupSummary {
                count: 3,
                sum: 220,
                min: -20,
                max: 120,
            })
        );
        stats.remove(1);
        stats.remove(2);
        stats.replace(3, "b", 7);
        assert_eq!(stats.group(&"a"), None);
        assert_eq!(
            stats.summaries(),
            BTreeMap::from([(
                "b",
                GroupSummary {
                    count: 1,
                    sum: 7,
                    min: 7,
                    max: 7,
                }
            )])
        );
    }

    #[test]
    fn handles_extreme_i64_positive_and_negative_sums_without_overflow() {
        let mut stats = IncrementalGroupStats::default();
        stats.replace(1, 0_u8, i64::MAX);
        stats.replace(2, 0_u8, i64::MAX);
        assert_eq!(
            stats.group(&0_u8).unwrap().sum,
            i128::from(i64::MAX).saturating_mul(2)
        );
        stats.replace(3, 1_u8, i64::MIN);
        stats.replace(4, 1_u8, i64::MIN);
        assert_eq!(
            stats.group(&1_u8).unwrap().sum,
            i128::from(i64::MIN).saturating_mul(2)
        );
    }
}
