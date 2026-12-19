//! Plan deterministic acquisition order and strongest mode per record.
use std::collections::BTreeMap;

/// Returns distinct keys in ascending order with their strongest requested
/// access mode. `true` denotes exclusive, `false` shared. All callers must
/// acquire their complete plan in order without holding other locks.
#[must_use]
pub fn transaction_lock_order<K: Ord>(requests: &[(K, bool)]) -> BTreeMap<&K, bool> {
    let mut planned = BTreeMap::new();
    for (key, exclusive) in requests {
        planned
            .entry(key)
            .and_modify(|mode| *mode |= *exclusive)
            .or_insert(*exclusive);
    }
    planned
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn orders_keys_and_escalates_shared_to_exclusive() {
        assert_eq!(
            transaction_lock_order(&[("b", false), ("a", false), ("a", true)]),
            BTreeMap::from([(&"a", true), (&"b", false)])
        );
    }
    #[test]
    fn repeated_shared_requests_are_one_acquisition() {
        assert_eq!(
            transaction_lock_order(&[("a", false), ("a", false)]),
            BTreeMap::from([(&"a", false)])
        );
        assert!(transaction_lock_order::<u8>(&[]).is_empty());
    }
    #[test]
    fn later_shared_request_cannot_downgrade_exclusive_mode() {
        assert_eq!(
            transaction_lock_order(&[("a", true), ("a", false)]),
            BTreeMap::from([(&"a", true)])
        );
    }
}
