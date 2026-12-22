//! Sequential approval chain requiring each approver in order.

use std::fmt;

/// Invalid approval chain configuration.
#[derive(PartialEq, Eq)]
pub enum ChainConfigError<K> {
    /// The chain has no approvers.
    Empty,
    /// The same approver appears more than once; carries the repeated key.
    Duplicate(K),
}

impl<K> fmt::Debug for ChainConfigError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("Empty"),
            Self::Duplicate(_) => formatter.write_str("Duplicate(..)"),
        }
    }
}

impl<K> fmt::Display for ChainConfigError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("approval chain must not be empty"),
            Self::Duplicate(_) => formatter.write_str("duplicate approver in chain"),
        }
    }
}

impl<K> std::error::Error for ChainConfigError<K> {}

/// Outcome of an approval or rejection attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainOutcome {
    /// The current approver approved; the next approver is now current.
    Advanced {
        /// Index of the approver who must act next.
        next: usize,
    },
    /// The final approver approved; the chain is finished as approved.
    Approved,
    /// The current approver rejected; the chain is finished as rejected.
    Rejected,
    /// The caller is not the current approver; the chain is unchanged.
    NotCurrentApprover,
    /// The chain already finished; nothing changed.
    AlreadyFinished,
}

/// Snapshot of where an approval chain stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChainStatus<K> {
    /// Waiting on the approver at the given index.
    Pending {
        /// Index of the approver who must act next.
        index: usize,
    },
    /// Every approver approved in order.
    Approved,
    /// An approver rejected the chain.
    Rejected {
        /// The approver who rejected.
        by: K,
    },
}

/// Requires a fixed ordered list of approvers to approve one by one.
///
/// Only the current approver may approve or reject. Approval advances to
/// the next approver; rejection finishes the chain immediately.
#[derive(Debug)]
pub struct ApprovalChain<K: Eq + Clone> {
    approvers: Vec<K>,
    next_index: usize,
    rejected_by: Option<K>,
}

impl<K: Eq + Clone> ApprovalChain<K> {
    /// Creates a chain from approvers in their required order.
    ///
    /// # Errors
    /// Returns `Empty` with no approvers, or `Duplicate` carrying the
    /// first repeated approver key.
    pub fn new(approvers: Vec<K>) -> Result<Self, ChainConfigError<K>> {
        if approvers.is_empty() {
            return Err(ChainConfigError::Empty);
        }
        for (index, approver) in approvers.iter().enumerate() {
            if approvers[..index].contains(approver) {
                return Err(ChainConfigError::Duplicate(approver.clone()));
            }
        }
        Ok(Self {
            approvers,
            next_index: 0,
            rejected_by: None,
        })
    }

    /// Returns the approver who must act next, or `None` once finished.
    #[must_use]
    pub fn current_approver(&self) -> Option<&K> {
        if self.is_finished() {
            None
        } else {
            self.approvers.get(self.next_index)
        }
    }

    /// Records approval by the current approver and advances the chain.
    pub fn approve(&mut self, approver: &K) -> ChainOutcome {
        if self.is_finished() {
            return ChainOutcome::AlreadyFinished;
        }
        if self.current_approver() != Some(approver) {
            return ChainOutcome::NotCurrentApprover;
        }
        self.next_index = self.next_index.saturating_add(1);
        if self.next_index >= self.approvers.len() {
            ChainOutcome::Approved
        } else {
            ChainOutcome::Advanced {
                next: self.next_index,
            }
        }
    }

    /// Records rejection by the current approver, finishing the chain.
    pub fn reject(&mut self, approver: &K) -> ChainOutcome {
        if self.is_finished() {
            return ChainOutcome::AlreadyFinished;
        }
        if self.current_approver() != Some(approver) {
            return ChainOutcome::NotCurrentApprover;
        }
        self.rejected_by = Some(approver.clone());
        ChainOutcome::Rejected
    }

    /// Returns the chain status, cloning the rejecting approver if any.
    #[must_use]
    pub fn status(&self) -> ChainStatus<K> {
        if let Some(by) = &self.rejected_by {
            ChainStatus::Rejected { by: by.clone() }
        } else if self.next_index >= self.approvers.len() {
            ChainStatus::Approved
        } else {
            ChainStatus::Pending {
                index: self.next_index,
            }
        }
    }

    /// Returns `(approved_count, total)` for progress reporting.
    #[must_use]
    pub fn progress(&self) -> (usize, usize) {
        (self.next_index, self.approvers.len())
    }

    fn is_finished(&self) -> bool {
        self.rejected_by.is_some() || self.next_index >= self.approvers.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain(approvers: &[&str]) -> ApprovalChain<String> {
        ApprovalChain::new(
            approvers
                .iter()
                .map(|approver| (*approver).to_owned())
                .collect(),
        )
        .expect("test chain is valid")
    }

    #[test]
    fn empty_chain_is_rejected() {
        assert!(matches!(
            ApprovalChain::<String>::new(Vec::new()),
            Err(ChainConfigError::Empty)
        ));
    }

    #[test]
    fn duplicate_approver_is_returned_in_the_error() {
        let error = ApprovalChain::new(vec!["a".to_owned(), "b".to_owned(), "a".to_owned()])
            .expect_err("repeated approver is rejected");
        assert_eq!(error, ChainConfigError::Duplicate("a".to_owned()));
        let adjacent = ApprovalChain::new(vec!["x".to_owned(), "x".to_owned()])
            .expect_err("adjacent duplicate is rejected");
        assert_eq!(adjacent, ChainConfigError::Duplicate("x".to_owned()));
    }

    #[test]
    fn approvals_advance_in_order_until_approved() {
        let mut chain = chain(&["lead", "manager", "director"]);
        assert_eq!(chain.current_approver().map(String::as_str), Some("lead"));
        assert_eq!(chain.status(), ChainStatus::Pending { index: 0 });
        assert_eq!(chain.progress(), (0, 3));
        assert_eq!(
            chain.approve(&"lead".to_owned()),
            ChainOutcome::Advanced { next: 1 }
        );
        assert_eq!(
            chain.current_approver().map(String::as_str),
            Some("manager")
        );
        assert_eq!(
            chain.approve(&"manager".to_owned()),
            ChainOutcome::Advanced { next: 2 }
        );
        assert_eq!(
            chain.approve(&"director".to_owned()),
            ChainOutcome::Approved
        );
        assert_eq!(chain.status(), ChainStatus::Approved);
        assert_eq!(chain.current_approver(), None);
        assert_eq!(chain.progress(), (3, 3));
    }

    #[test]
    fn approval_by_non_current_approver_changes_nothing() {
        let mut chain = chain(&["lead", "manager"]);
        assert_eq!(
            chain.approve(&"manager".to_owned()),
            ChainOutcome::NotCurrentApprover
        );
        assert_eq!(
            chain.approve(&"stranger".to_owned()),
            ChainOutcome::NotCurrentApprover
        );
        assert_eq!(chain.current_approver().map(String::as_str), Some("lead"));
        assert_eq!(chain.status(), ChainStatus::Pending { index: 0 });
        assert_eq!(chain.progress(), (0, 2));
    }

    #[test]
    fn rejection_by_current_approver_finishes_the_chain() {
        let mut chain = chain(&["lead", "manager", "director"]);
        assert_eq!(
            chain.approve(&"lead".to_owned()),
            ChainOutcome::Advanced { next: 1 }
        );
        assert_eq!(chain.reject(&"manager".to_owned()), ChainOutcome::Rejected);
        assert_eq!(
            chain.status(),
            ChainStatus::Rejected {
                by: "manager".to_owned()
            }
        );
        assert_eq!(chain.current_approver(), None);
        assert_eq!(chain.progress(), (1, 3));
        assert_eq!(
            chain.approve(&"director".to_owned()),
            ChainOutcome::AlreadyFinished
        );
        assert_eq!(
            chain.reject(&"director".to_owned()),
            ChainOutcome::AlreadyFinished
        );
        assert_eq!(chain.progress(), (1, 3));
    }

    #[test]
    fn rejection_by_non_current_approver_changes_nothing() {
        let mut chain = chain(&["lead", "manager"]);
        assert_eq!(
            chain.reject(&"manager".to_owned()),
            ChainOutcome::NotCurrentApprover
        );
        assert_eq!(chain.status(), ChainStatus::Pending { index: 0 });
        assert_eq!(chain.progress(), (0, 2));
        assert_eq!(
            chain.approve(&"lead".to_owned()),
            ChainOutcome::Advanced { next: 1 }
        );
    }

    #[test]
    fn finished_approved_chain_rejects_further_actions() {
        let mut chain = chain(&["only"]);
        assert_eq!(chain.approve(&"only".to_owned()), ChainOutcome::Approved);
        assert_eq!(
            chain.approve(&"only".to_owned()),
            ChainOutcome::AlreadyFinished
        );
        assert_eq!(
            chain.reject(&"only".to_owned()),
            ChainOutcome::AlreadyFinished
        );
        assert_eq!(chain.status(), ChainStatus::Approved);
        assert_eq!(chain.progress(), (1, 1));
    }

    #[test]
    fn single_approver_can_reject_immediately() {
        let mut chain = chain(&["only"]);
        assert_eq!(chain.reject(&"only".to_owned()), ChainOutcome::Rejected);
        assert_eq!(
            chain.status(),
            ChainStatus::Rejected {
                by: "only".to_owned()
            }
        );
        assert_eq!(chain.progress(), (0, 1));
    }
}
