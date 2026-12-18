//! Deterministic changes between complete byte-record snapshots.

use crate::mutation::Mutation;
use std::collections::BTreeMap;

/// Produces one mutation per changed key, in ascending key order.
/// Applying the result to `before` reconstructs `after`.
#[must_use]
pub fn snapshot_diff(
    before: &BTreeMap<Vec<u8>, Vec<u8>>,
    after: &BTreeMap<Vec<u8>, Vec<u8>>,
) -> Vec<Mutation> {
    let mut mutations = Vec::new();
    for (key, value) in after {
        if before.get(key) != Some(value) {
            mutations.push(Mutation::Put {
                key: key.clone(),
                value: value.clone(),
            });
        }
    }
    for key in before.keys() {
        if !after.contains_key(key) {
            mutations.push(Mutation::Delete { key: key.clone() });
        }
    }
    mutations.sort_by(|a, b| a.key().cmp(b.key()));
    mutations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applying_ordered_difference_reconstructs_target_records() {
        let before = BTreeMap::from([(vec![1], vec![8]), (vec![2], vec![9]), (vec![4], vec![0])]);
        let after = BTreeMap::from([(vec![0], vec![]), (vec![2], vec![3]), (vec![4], vec![0])]);
        let mutations = snapshot_diff(&before, &after);
        assert_eq!(
            mutations.iter().map(Mutation::key).collect::<Vec<_>>(),
            [&[0][..], &[1][..], &[2][..]]
        );
        let mut reconstructed = before;
        for mutation in mutations {
            mutation.apply(&mut reconstructed);
        }
        assert_eq!(reconstructed, after);
        assert_eq!(snapshot_diff(&after, &after), []);
        assert_eq!(snapshot_diff(&BTreeMap::new(), &BTreeMap::new()), []);
    }
}
