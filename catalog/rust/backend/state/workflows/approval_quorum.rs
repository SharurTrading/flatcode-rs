//! Threshold approval over a fixed roster with one immutable vote per member.
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroUsize;

/// Current decision status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApprovalOutcome {
    /// Threshold reached.
    Approved,
    /// Threshold cannot be met even if all remaining votes approve.
    Rejected,
    /// Additional votes may change the decision.
    Pending,
}

/// A fixed reviewer roster and its distinct decisions.
#[derive(Debug)]
pub struct ApprovalQuorum<K> {
    roster: BTreeSet<K>,
    required: NonZeroUsize,
    votes: BTreeMap<K, bool>,
}
impl<K: Ord> ApprovalQuorum<K> {
    /// Creates a quorum if the threshold can be met by its roster.
    #[must_use]
    pub fn new(roster: BTreeSet<K>, required: NonZeroUsize) -> Option<Self> {
        (required.get() <= roster.len()).then_some(Self {
            roster,
            required,
            votes: BTreeMap::new(),
        })
    }
    /// Records one vote, rejecting unknown reviewers and repeated votes.
    pub fn vote(&mut self, key: K, approved: bool) -> bool {
        if !self.roster.contains(&key) || self.votes.contains_key(&key) {
            return false;
        }
        self.votes.insert(key, approved);
        true
    }
    /// Reports whether the final threshold has been reached or is impossible.
    #[must_use]
    pub fn outcome(&self) -> ApprovalOutcome {
        let yes = self.votes.values().filter(|approved| **approved).count();
        let remaining = self.roster.len().saturating_sub(self.votes.len());
        if yes >= self.required.get() {
            ApprovalOutcome::Approved
        } else if yes.saturating_add(remaining) < self.required.get() {
            ApprovalOutcome::Rejected
        } else {
            ApprovalOutcome::Pending
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approval_requires_distinct_eligible_reviewers() {
        let mut approval = ApprovalQuorum::new(
            BTreeSet::from(["a", "b", "c"]),
            NonZeroUsize::new(2).expect("positive"),
        )
        .expect("feasible");
        assert_eq!(approval.outcome(), ApprovalOutcome::Pending);
        assert!(approval.vote("a", true));
        assert!(!approval.vote("a", true));
        assert!(!approval.vote("unknown", true));
        assert_eq!(approval.outcome(), ApprovalOutcome::Pending);
        assert!(approval.vote("b", true));
        assert_eq!(approval.outcome(), ApprovalOutcome::Approved);
    }
    #[test]
    fn exact_roster_threshold_is_impossible_after_rejection() {
        let mut approval = ApprovalQuorum::new(
            BTreeSet::from(["a", "b"]),
            NonZeroUsize::new(2).expect("positive"),
        )
        .expect("feasible");
        assert!(approval.vote("a", false));
        assert!(!approval.vote("a", true));
        assert_eq!(approval.outcome(), ApprovalOutcome::Rejected);
    }
    #[test]
    fn impossible_threshold_has_no_initial_workflow() {
        assert!(ApprovalQuorum::<u8>::new(BTreeSet::new(), NonZeroUsize::MIN).is_none());
    }
}
