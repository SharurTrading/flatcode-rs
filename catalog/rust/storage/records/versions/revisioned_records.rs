//! Materialized byte records with contiguous revision application.

use crate::mutation::Mutation;
use std::collections::BTreeMap;

/// Why a change batch cannot be applied.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RevisionError {
    /// The next revision was not representable.
    Exhausted,
    /// Revision is not exactly one greater than the current revision.
    OutOfOrder,
    /// Empty batches cannot represent committed changes.
    Empty,
}

impl std::fmt::Display for RevisionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid revision: {self:?}")
    }
}

impl std::error::Error for RevisionError {}

/// A projection of a contiguous sequence of committed changes.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct RevisionedRecords {
    revision: u64,
    records: BTreeMap<Vec<u8>, Vec<u8>>,
}

impl RevisionedRecords {
    /// Starts from a caller-validated checkpoint.
    #[must_use]
    pub fn from_checkpoint(revision: u64, records: BTreeMap<Vec<u8>, Vec<u8>>) -> Self {
        Self { revision, records }
    }

    /// Returns the last applied revision, initially zero.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns the current record values.
    #[must_use]
    pub const fn records(&self) -> &BTreeMap<Vec<u8>, Vec<u8>> {
        &self.records
    }

    /// Applies a nonempty sequence at the next revision, in input order.
    ///
    /// # Errors
    ///
    /// Rejects revision gaps, duplicates, exhausted revisions and empty batches
    /// without changing state.
    pub fn apply(&mut self, revision: u64, mutations: &[Mutation]) -> Result<(), RevisionError> {
        let next = self
            .revision
            .checked_add(1)
            .ok_or(RevisionError::Exhausted)?;
        if revision != next {
            return Err(RevisionError::OutOfOrder);
        }
        if mutations.is_empty() {
            return Err(RevisionError::Empty);
        }
        for mutation in mutations {
            mutation.clone().apply(&mut self.records);
        }
        self.revision = revision;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_contiguous_nonempty_revisions_and_rejects_invalid_revisions() {
        let mut state = RevisionedRecords::default();
        let put = Mutation::Put {
            key: vec![1],
            value: vec![2],
        };
        let delete = Mutation::Delete { key: vec![1] };
        assert_eq!(
            state.apply(2, std::slice::from_ref(&put)),
            Err(RevisionError::OutOfOrder)
        );
        assert_eq!(state.apply(1, &[]), Err(RevisionError::Empty));
        assert_eq!(state.revision(), 0);
        state
            .apply(1, &[put.clone(), delete])
            .expect("first revision applies mutations in order");
        assert!(state.records().is_empty());
        state.apply(2, &[put]).expect("second revision applied");
        assert_eq!(state.records().get(&[1][..]), Some(&vec![2]));
        assert_eq!(state.apply(2, &[]), Err(RevisionError::OutOfOrder));
    }

    #[test]
    fn maximum_revision_rejects_further_changes() {
        let mut exhausted = RevisionedRecords::from_checkpoint(u64::MAX, BTreeMap::new());
        assert_eq!(exhausted.apply(0, &[]), Err(RevisionError::Exhausted));
    }
}
