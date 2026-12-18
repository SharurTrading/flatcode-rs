//! Ordered byte-key writes and deletes for replayable storage.

use std::collections::BTreeMap;

/// A change to a byte-keyed record. Empty keys and values are legal.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Mutation {
    /// Replaces or creates a value.
    Put {
        /// Record identifier.
        key: Vec<u8>,
        /// Replacement value.
        value: Vec<u8>,
    },
    /// Removes a record if present.
    Delete {
        /// Record identifier.
        key: Vec<u8>,
    },
}

impl Mutation {
    /// Returns the affected record's key.
    #[must_use]
    pub fn key(&self) -> &[u8] {
        match self {
            Self::Put { key, .. } | Self::Delete { key } => key,
        }
    }

    /// Applies this change, returning the previous value, if any.
    pub fn apply(self, records: &mut BTreeMap<Vec<u8>, Vec<u8>>) -> Option<Vec<u8>> {
        match self {
            Self::Put { key, value } => records.insert(key, value),
            Self::Delete { key } => records.remove(&key),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_and_delete_return_previous_values() {
        let mut records = BTreeMap::new();
        let put = Mutation::Put {
            key: vec![],
            value: vec![1],
        };
        assert_eq!(put.key(), []);
        assert_eq!(put.apply(&mut records), None);
        assert_eq!(
            Mutation::Put {
                key: vec![],
                value: vec![]
            }
            .apply(&mut records),
            Some(vec![1])
        );
        let delete = Mutation::Delete { key: vec![] };
        assert_eq!(delete.clone().apply(&mut records), Some(vec![]));
        assert_eq!(delete.apply(&mut records), None);
        assert!(records.is_empty());
    }
}
