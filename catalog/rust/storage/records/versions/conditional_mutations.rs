//! Optimistic value preconditions for multi-key record updates.

use crate::mutation::Mutation;
use std::collections::{BTreeMap, BTreeSet};

/// A write or delete conditioned on an expected record value.
#[derive(Debug, Eq, PartialEq)]
pub struct ConditionalMutation {
    /// Expected current value, or absence.
    pub expected: Option<Vec<u8>>,
    /// Change proposed for the key.
    pub change: Mutation,
}

/// Rejection of a set of preconditions.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ConditionError {
    /// More than one condition was attached to a key.
    DuplicateKey,
    /// An expected value differed from the current snapshot.
    Conflict,
}

/// Checks all conditions against the same snapshot and returns proposed mutations.
/// The caller must commit against that snapshot's revision to prevent races.
///
/// # Errors
///
/// Rejects duplicate keys or any unmet condition without mutating the snapshot.
pub fn conditional_mutations(
    records: &BTreeMap<Vec<u8>, Vec<u8>>,
    conditions: &[ConditionalMutation],
) -> Result<Vec<Mutation>, ConditionError> {
    let mut seen = BTreeSet::new();
    for condition in conditions {
        let key = condition.change.key();
        if !seen.insert(key) {
            return Err(ConditionError::DuplicateKey);
        }
        if records.get(key) != condition.expected.as_ref() {
            return Err(ConditionError::Conflict);
        }
    }
    Ok(conditions
        .iter()
        .map(|condition| condition.change.clone())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_matching_values_and_rejects_duplicate_keys_or_conflicts() {
        let records = BTreeMap::from([(vec![1], vec![])]);
        let change = ConditionalMutation {
            expected: Some(vec![]),
            change: Mutation::Delete { key: vec![1] },
        };
        assert_eq!(
            conditional_mutations(&records, std::slice::from_ref(&change)),
            Ok(vec![change.change.clone()])
        );
        let duplicate = ConditionalMutation {
            expected: Some(vec![]),
            change: change.change.clone(),
        };
        assert_eq!(
            conditional_mutations(&records, &[change, duplicate]),
            Err(ConditionError::DuplicateKey)
        );
        let missing = ConditionalMutation {
            expected: None,
            change: Mutation::Delete { key: vec![1] },
        };
        assert_eq!(
            conditional_mutations(&records, &[missing]),
            Err(ConditionError::Conflict)
        );
        assert_eq!(conditional_mutations(&records, &[]), Ok(vec![]));
    }
}
