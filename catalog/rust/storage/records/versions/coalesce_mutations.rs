//! Coalescing a batch for final-state application.

use crate::mutation::Mutation;
use std::collections::BTreeMap;

/// Retains the last mutation for each key in ascending key order.
///
/// The coalesced mutations produce the same final records as the entire batch
/// when applied to the same starting map. Intermediate events are discarded.
#[must_use]
pub fn coalesce_mutations(mutations: Vec<Mutation>) -> Vec<Mutation> {
    let mut latest = BTreeMap::new();
    for mutation in mutations {
        latest.insert(mutation.key().to_vec(), mutation);
    }
    latest.into_values().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesced_changes_preserve_final_record_state() {
        let mutations = vec![
            Mutation::Put {
                key: vec![1],
                value: vec![2],
            },
            Mutation::Delete { key: vec![0] },
            Mutation::Delete { key: vec![1] },
            Mutation::Put {
                key: vec![0],
                value: vec![],
            },
        ];
        let mut original = BTreeMap::from([(vec![0], vec![7]), (vec![2], vec![9])]);
        let mut compressed = original.clone();
        let coalesced = coalesce_mutations(mutations.clone());
        assert_eq!(coalesced.len(), 2);
        assert_eq!(coalesced[0].key(), &[0]);
        for mutation in mutations {
            mutation.apply(&mut original);
        }
        for mutation in coalesced {
            mutation.apply(&mut compressed);
        }
        assert_eq!(original, compressed);
        assert_eq!(coalesce_mutations(vec![]), []);
    }
}
