//! Distinct-domain placement with occupancy-aware ordering.
use std::collections::BTreeMap;

/// Selects distinct domains with room for one more replica. Entries contain
/// (occupied slots, total slots); ties use domain key order. Returns `None`
/// if too few domains are available.
#[must_use]
pub fn placement_spread<K: Ord>(
    domains: &BTreeMap<K, (u64, u64)>,
    replicas: usize,
) -> Option<Vec<&K>> {
    let mut available: Vec<_> = domains
        .iter()
        .filter(|(_, (used, capacity))| used < capacity)
        .collect();
    available.sort_by_key(|(_, (used, _))| *used);
    (available.len() >= replicas).then(|| {
        available
            .into_iter()
            .take(replicas)
            .map(|(key, _)| key)
            .collect()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn distributes_replicas_to_least_occupied_distinct_domains() {
        let domains = BTreeMap::from([("a", (2, 4)), ("b", (1, 3)), ("c", (0, 0)), ("d", (1, 2))]);
        assert_eq!(placement_spread(&domains, 2), Some(vec![&"b", &"d"]));
    }
    #[test]
    fn empty_request_needs_no_domain() {
        assert_eq!(placement_spread::<u8>(&BTreeMap::new(), 0), Some(vec![]));
    }
    #[test]
    fn refuses_to_place_two_replicas_in_one_domain() {
        let domains = BTreeMap::from([("a", (0, 99)), ("b", (1, 1))]);
        assert_eq!(placement_spread(&domains, 2), None);
    }
}
