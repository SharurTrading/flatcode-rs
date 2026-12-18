//! Capturing inverse mutations for a batch before applying its changes.

use crate::mutation::Mutation;
use std::collections::{BTreeMap, BTreeSet};

/// Creates one inverse change per touched key from the actual pre-batch state.
/// Applying the inverse after the original batch restores the initial records.
#[must_use]
pub fn undo_mutations(
    records: &BTreeMap<Vec<u8>, Vec<u8>>,
    mutations: &[Mutation],
) -> Vec<Mutation> {
    let keys: BTreeSet<_> = mutations.iter().map(Mutation::key).collect();
    keys.into_iter()
        .map(|key| match records.get(key) {
            Some(value) => Mutation::Put {
                key: key.to_vec(),
                value: value.clone(),
            },
            None => Mutation::Delete { key: key.to_vec() },
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_changes_restore_original_records() {
        let mut records = BTreeMap::from([(vec![1], vec![9]), (vec![3], vec![8])]);
        let original = records.clone();
        let mutations = [
            Mutation::Delete { key: vec![1] },
            Mutation::Put {
                key: vec![2],
                value: vec![],
            },
            Mutation::Put {
                key: vec![1],
                value: vec![0],
            },
        ];
        let inverse = undo_mutations(&records, &mutations);
        assert_eq!(inverse.len(), 2);
        for mutation in mutations.into_iter().chain(inverse) {
            mutation.apply(&mut records);
        }
        assert_eq!(records, original);
        assert_eq!(undo_mutations(&records, &[]), []);
    }
}
