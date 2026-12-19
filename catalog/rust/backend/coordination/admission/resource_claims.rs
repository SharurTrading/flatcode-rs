//! Atomic reservations across several independent resource budgets.
use std::collections::BTreeMap;

/// Tracks resource capacity remaining and per-job reservations.
#[derive(Debug)]
pub struct ResourceClaims<K, R> {
    available: BTreeMap<R, u64>,
    claims: BTreeMap<K, BTreeMap<R, u64>>,
}
impl<K: Ord, R: Ord> ResourceClaims<K, R> {
    /// Creates a resource pool with no reservations.
    #[must_use]
    pub fn new(capacities: BTreeMap<R, u64>) -> Self {
        Self {
            available: capacities,
            claims: BTreeMap::new(),
        }
    }
    /// Reserves all requested resources together.
    /// # Errors
    /// Returns the key and requested quantities unchanged when the identity is
    /// already reserved or any resource is unknown or lacks capacity.
    pub fn reserve(
        &mut self,
        key: K,
        requested: BTreeMap<R, u64>,
    ) -> Result<(), (K, BTreeMap<R, u64>)> {
        if self.claims.contains_key(&key)
            || requested.iter().any(|(resource, amount)| {
                self.available
                    .get(resource)
                    .is_none_or(|capacity| capacity < amount)
            })
        {
            return Err((key, requested));
        }
        for (resource, amount) in &requested {
            if let Some(available) = self.available.get_mut(resource) {
                *available = available.saturating_sub(*amount);
            }
        }
        self.claims.insert(key, requested);
        Ok(())
    }
    /// Releases all resources held by the reservation.
    pub fn release(&mut self, key: &K) -> bool {
        let Some(claim) = self.claims.remove(key) else {
            return false;
        };
        for (resource, amount) in claim {
            if let Some(available) = self.available.get_mut(&resource) {
                *available = available.saturating_add(amount);
            }
        }
        true
    }
    /// Returns available units, or `None` for an unknown resource.
    #[must_use]
    pub fn available(&self, resource: &R) -> Option<u64> {
        self.available.get(resource).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reserves_and_restores_all_resources() {
        let mut pool = ResourceClaims::new(BTreeMap::from([("cpu", 4), ("memory", 10)]));
        assert_eq!(
            pool.reserve(1, BTreeMap::from([("cpu", 3), ("memory", 8)])),
            Ok(())
        );
        assert_eq!(pool.available(&"cpu"), Some(1));
        assert_eq!(pool.available(&"memory"), Some(2));
        assert!(pool.release(&1));
        assert_eq!(pool.available(&"cpu"), Some(4));
        assert_eq!(pool.available(&"memory"), Some(10));
    }
    #[test]
    fn exact_maximum_reservation_releases_without_overflow() {
        let mut pool = ResourceClaims::new(BTreeMap::from([("cpu", u64::MAX)]));
        assert_eq!(pool.reserve(1, BTreeMap::from([("cpu", u64::MAX)])), Ok(()));
        assert_eq!(pool.available(&"cpu"), Some(0));
        assert!(pool.release(&1));
        assert!(!pool.release(&1));
        assert_eq!(pool.available(&"cpu"), Some(u64::MAX));
    }
    #[test]
    fn rejects_unknown_shortage_and_duplicate_without_partial_reservation() {
        let mut pool = ResourceClaims::new(BTreeMap::from([("cpu", 4), ("memory", 10)]));
        let invalid = BTreeMap::from([("cpu", 1), ("memory", 11)]);
        assert_eq!(pool.reserve(1, invalid.clone()), Err((1, invalid)));
        let unknown = BTreeMap::from([("cpu", 1), ("gpu", 0)]);
        assert_eq!(pool.reserve(1, unknown.clone()), Err((1, unknown)));
        assert_eq!(pool.available(&"cpu"), Some(4));
        assert_eq!(pool.reserve(1, BTreeMap::from([("cpu", 1)])), Ok(()));
        assert_eq!(pool.reserve(1, BTreeMap::new()), Err((1, BTreeMap::new())));
        assert_eq!(pool.available(&"cpu"), Some(3));
    }
}
