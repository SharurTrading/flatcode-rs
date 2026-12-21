//! Track a fixed group's preparation votes and produce an irrevocable commit or abort decision.

use std::collections::BTreeSet;

/// Current preparation decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Waiting for remaining participant votes.
    Pending,
    /// Every participant prepared.
    Commit,
    /// A participant rejected preparation.
    Abort,
}

/// Invalid participant set or vote.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoteError {
    /// Participant set is empty or contains duplicates.
    Participants,
    /// Vote participant is unknown.
    Unknown,
    /// A participant has already voted.
    Duplicate,
    /// A terminal decision already exists.
    Decided,
}

/// Preparation vote accumulator.
pub struct UnanimousPreparation<K: Ord> {
    participants: BTreeSet<K>,
    prepared: BTreeSet<K>,
    decision: Decision,
}

impl<K: Ord + Clone> UnanimousPreparation<K> {
    /// Construct an undecided preparation phase.
    ///
    /// # Errors
    /// Rejects empty participant sets and duplicates.
    pub fn new(participants: &[K]) -> Result<Self, VoteError> {
        let participants_set: BTreeSet<_> = participants.iter().cloned().collect();
        if participants_set.is_empty() || participants_set.len() != participants.len() {
            return Err(VoteError::Participants);
        }
        Ok(Self {
            participants: participants_set,
            prepared: BTreeSet::new(),
            decision: Decision::Pending,
        })
    }

    /// Register one vote and return the resulting decision.
    ///
    /// # Errors
    /// Rejects unknown, duplicate or post-decision votes.
    pub fn vote(&mut self, member: &K, prepared: bool) -> Result<Decision, VoteError> {
        if self.decision != Decision::Pending {
            return Err(VoteError::Decided);
        }
        if !self.participants.contains(member) {
            return Err(VoteError::Unknown);
        }
        if self.prepared.contains(member) {
            return Err(VoteError::Duplicate);
        }
        if prepared {
            self.prepared.insert(member.clone());
            if self.prepared.len() == self.participants.len() {
                self.decision = Decision::Commit;
            }
        } else {
            self.decision = Decision::Abort;
        }
        Ok(self.decision)
    }

    /// Return the current preparation decision.
    #[must_use]
    pub const fn decision(&self) -> Decision {
        self.decision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commits_only_after_unanimous_distinct_preparation() {
        let mut phase = UnanimousPreparation::new(&[1, 2]).expect("valid");
        assert_eq!(phase.vote(&1, true), Ok(Decision::Pending));
        assert_eq!(phase.vote(&1, true), Err(VoteError::Duplicate));
        assert_eq!(phase.vote(&2, true), Ok(Decision::Commit));
        assert_eq!(phase.vote(&1, false), Err(VoteError::Decided));
        assert_eq!(phase.decision(), Decision::Commit);
    }

    #[test]
    fn abort_is_irrevocable() {
        let mut phase = UnanimousPreparation::new(&[1, 2]).expect("valid");
        assert_eq!(phase.vote(&2, false), Ok(Decision::Abort));
        assert_eq!(phase.vote(&1, true), Err(VoteError::Decided));
        assert_eq!(phase.decision(), Decision::Abort);
    }
}
