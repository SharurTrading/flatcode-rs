//! Reserve one eligible resource per request, with reuse across rounds.
//!
//! ```rust
//! use app_components::best_fit_pool::BestFitPool;
//! use std::collections::BTreeMap;
//! let crews = BTreeMap::from([(1, 8), (2, 5)]);
//! let mut pool = BestFitPool::new(&crews, |capacity| *capacity);
//! assert_eq!(pool.take(4, |_| true), Some(2));
//! assert_eq!(pool.take(4, |_| true), Some(1));
//! pool.reset();
//! assert_eq!(pool.take(4, |_| true), Some(2));
//! ```

use std::collections::BTreeMap;

/// A fixed resource snapshot. Selection is greedy in caller order.
#[derive(Debug)]
pub struct BestFitPool<'a, T> {
    available: BTreeMap<(u64, u64), &'a T>,
    reserved: Vec<((u64, u64), &'a T)>,
}

impl<'a, T> BestFitPool<'a, T> {
    /// Index each unique ID once by its capacity at the start of the snapshot.
    pub fn new(resources: &'a BTreeMap<u64, T>, capacity: impl Fn(&T) -> u64) -> Self {
        Self {
            available: resources
                .iter()
                .map(|(&id, resource)| ((capacity(resource), id), resource))
                .collect(),
            reserved: Vec::new(),
        }
    }

    /// Reserve the smallest eligible capacity at or above the minimum, then the lowest ID.
    /// Rejected candidates remain available. The predicate can scan the entire qualifying range.
    pub fn take(&mut self, minimum: u64, eligible: impl Fn(&T) -> bool) -> Option<u64> {
        let (&key, _) = self
            .available
            .range((minimum, 0)..)
            .find(|(_, resource)| eligible(resource))?;
        let reservation = self.available.remove_entry(&key)?;
        self.reserved.push(reservation);
        Some(key.1)
    }

    /// Make all reservations available again for the next round.
    pub fn reset(&mut self) {
        self.available.extend(self.reserved.drain(..));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_skipped_resource_can_serve_the_next_request() {
        let resources = BTreeMap::from([(1, 9), (2, 7), (3, 7)]);
        let mut pool = BestFitPool::new(&resources, |&size| size);
        assert_eq!(pool.take(7, |&size| size > 9), None);
        assert_eq!(pool.take(7, |&size| size > 7), Some(1));
        assert_eq!(pool.take(7, |_| true), Some(2));
        assert_eq!(pool.take(7, |_| true), Some(3));
        assert_eq!(pool.take(0, |_| true), None);
    }

    #[test]
    fn exact_limits_and_repeated_resets_preserve_all_resources() {
        let resources = BTreeMap::from([(u64::MAX, u64::MAX), (0, 0)]);
        let mut pool = BestFitPool::new(&resources, |&size| size);
        for _ in 0..2 {
            assert_eq!(pool.take(u64::MAX, |_| true), Some(u64::MAX));
            assert_eq!(pool.take(1, |_| true), None);
            assert_eq!(pool.take(0, |_| true), Some(0));
            pool.reset();
            pool.reset();
        }
    }

    #[test]
    fn rounds_match_a_fresh_scan_with_changing_eligibility() {
        let resources = BTreeMap::from([(1, (3, "east")), (2, (2, "west")), (3, (2, "east"))]);
        let mut pool = BestFitPool::new(&resources, |r| r.0);
        for first in 0..=4 {
            for second in 0..=4 {
                let mut taken = BTreeSet::new();
                for (minimum, venue) in
                    [(first, "east"), (second, "east"), (1, "west"), (0, "east")]
                {
                    let expected = resources
                        .iter()
                        .filter(|&(id, &(size, site))| {
                            !taken.contains(id) && size >= minimum && site == venue
                        })
                        .map(|(&id, &(size, _))| (size, id))
                        .min()
                        .map(|(_, id)| id);
                    assert_eq!(pool.take(minimum, |r| r.1 == venue), expected);
                    taken.extend(expected);
                }
                pool.reset();
            }
        }
    }
}
