//! Point-in-time lookup of records with retained deletion history.

use crate::mutation::Mutation;
use std::collections::BTreeMap;

/// Reason a historical update or query was rejected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryRevisionError {
    /// Revision did not immediately follow the current revision.
    NonContiguous,
    /// Requested revision is beyond available history.
    Future,
    /// A commit contained no changes.
    Empty,
}

/// Byte records retaining every key's history, including deletion markers.
#[derive(Debug, Default)]
pub struct HistoricalRecords {
    revision: u64,
    records: BTreeMap<Vec<u8>, BTreeMap<u64, Option<Vec<u8>>>>,
}

impl HistoricalRecords {
    /// Applies ordered changes at a contiguous revision, retaining the final
    /// value per key for that revision.
    ///
    /// # Errors
    ///
    /// Rejects noncontiguous revisions or empty batches without changing history.
    pub fn apply(
        &mut self,
        revision: u64,
        mutations: &[Mutation],
    ) -> Result<(), HistoryRevisionError> {
        if self.revision.checked_add(1) != Some(revision) {
            return Err(HistoryRevisionError::NonContiguous);
        }
        if mutations.is_empty() {
            return Err(HistoryRevisionError::Empty);
        }
        for mutation in mutations {
            let value = match mutation {
                Mutation::Put { value, .. } => Some(value.clone()),
                Mutation::Delete { .. } => None,
            };
            self.records
                .entry(mutation.key().to_vec())
                .or_default()
                .insert(revision, value);
        }
        self.revision = revision;
        Ok(())
    }

    /// Looks up the record at a historical revision.
    ///
    /// # Errors
    ///
    /// Rejects revisions later than the most recent accepted commit.
    pub fn get_at(&self, key: &[u8], revision: u64) -> Result<Option<&[u8]>, HistoryRevisionError> {
        if revision > self.revision {
            return Err(HistoryRevisionError::Future);
        }
        Ok(self
            .records
            .get(key)
            .and_then(|history| history.range(..=revision).next_back())
            .and_then(|(_, value)| value.as_deref()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_each_revision_and_rejects_noncontiguous_or_future_revisions() {
        let mut history = HistoricalRecords::default();
        let put = Mutation::Put {
            key: vec![1],
            value: vec![2],
        };
        assert_eq!(history.get_at(&[1], 0), Ok(None));
        assert_eq!(
            history.apply(2, std::slice::from_ref(&put)),
            Err(HistoryRevisionError::NonContiguous)
        );
        history.apply(1, &[put]).expect("initial revision applied");
        history
            .apply(2, &[Mutation::Delete { key: vec![1] }])
            .expect("deletion revision applied");
        history
            .apply(
                3,
                &[
                    Mutation::Delete { key: vec![1] },
                    Mutation::Put {
                        key: vec![1],
                        value: vec![],
                    },
                ],
            )
            .expect("replacement revision applied");
        assert_eq!(history.get_at(&[1], 1), Ok(Some(&[2][..])));
        assert_eq!(history.get_at(&[1], 2), Ok(None));
        assert_eq!(history.get_at(&[1], 3), Ok(Some(&[][..])));
        assert_eq!(history.get_at(&[1], 4), Err(HistoryRevisionError::Future));
        assert_eq!(history.apply(4, &[]), Err(HistoryRevisionError::Empty));
    }
}
