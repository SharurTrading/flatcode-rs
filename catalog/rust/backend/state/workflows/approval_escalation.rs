//! An approval chain whose waiting time on each approver escalates.

use std::fmt;

use crate::approval_chain::{ApprovalChain, ChainConfigError, ChainOutcome, ChainStatus};
use crate::timeout_escalation::{EscalationConfigError, TimeoutEscalation};

/// Invalid configuration for an [`ApprovalEscalation`].
pub enum EscalationChainError<K> {
    /// The approval chain configuration is invalid.
    Chain(ChainConfigError<K>),
    /// The escalation threshold configuration is invalid.
    Escalation(EscalationConfigError),
}

impl<K> fmt::Debug for EscalationChainError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chain(_) => formatter.write_str("Chain(..)"),
            Self::Escalation(error) => formatter.debug_tuple("Escalation").field(error).finish(),
        }
    }
}

impl<K> fmt::Display for EscalationChainError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Chain(error) => error.fmt(formatter),
            Self::Escalation(error) => error.fmt(formatter),
        }
    }
}

impl<K> std::error::Error for EscalationChainError<K> {}

/// Couples an [`ApprovalChain`] with a per-approver [`TimeoutEscalation`].
///
/// The escalation timer starts at construction and restarts whenever an
/// approval advances the chain or finishes it as approved, so each
/// approver gets a fresh escalation window. Approvals from anyone else,
/// rejections, and actions after the chain finishes leave the timer
/// alone. No escalation level is reported once the chain has finished.
#[derive(Debug)]
pub struct ApprovalEscalation<K: Eq + Clone> {
    chain: ApprovalChain<K>,
    escalation: TimeoutEscalation,
}

impl<K: Eq + Clone> ApprovalEscalation<K> {
    /// Creates a chain with its escalation timer armed at `start_tick`.
    ///
    /// # Errors
    /// Returns the chain error when `approvers` is empty or repeats an
    /// approver, or the escalation error when `level_after_ticks` is
    /// empty or does not strictly increase. The chain is validated first.
    pub fn new(
        approvers: Vec<K>,
        level_after_ticks: Vec<u64>,
        start_tick: u64,
    ) -> Result<Self, EscalationChainError<K>> {
        let chain = ApprovalChain::new(approvers).map_err(EscalationChainError::Chain)?;
        let mut escalation =
            TimeoutEscalation::new(level_after_ticks).map_err(EscalationChainError::Escalation)?;
        escalation.start(start_tick);
        Ok(Self { chain, escalation })
    }

    /// Records approval by the current approver at `now_tick`.
    ///
    /// An approval that advances the chain or finishes it as approved
    /// restarts the escalation timer at `now_tick`; any other outcome
    /// leaves the timer unchanged.
    pub fn approve(&mut self, approver: &K, now_tick: u64) -> ChainOutcome {
        let outcome = self.chain.approve(approver);
        if matches!(
            outcome,
            ChainOutcome::Advanced { .. } | ChainOutcome::Approved
        ) {
            self.escalation.start(now_tick);
        }
        outcome
    }

    /// Records rejection by the current approver, finishing the chain.
    pub fn reject(&mut self, approver: &K) -> ChainOutcome {
        self.chain.reject(approver)
    }

    /// Returns the approver who must act next, or `None` once finished.
    #[must_use]
    pub fn current_approver(&self) -> Option<&K> {
        self.chain.current_approver()
    }

    /// Returns the escalation level for the current approver's wait.
    ///
    /// Returns `None` once the chain is approved or rejected.
    #[must_use]
    pub fn escalation_level(&self, now_tick: u64) -> Option<usize> {
        if matches!(self.chain.status(), ChainStatus::Pending { .. }) {
            self.escalation.level(now_tick)
        } else {
            None
        }
    }

    /// Returns the chain status, cloning the rejecting approver if any.
    #[must_use]
    pub fn status(&self) -> ChainStatus<K> {
        self.chain.status()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn approval_escalation() -> ApprovalEscalation<String> {
        ApprovalEscalation::new(
            vec!["lead".to_owned(), "manager".to_owned()],
            vec![10, 30],
            100,
        )
        .expect("test configuration is valid")
    }

    #[test]
    fn invalid_chain_and_escalation_configs_are_wrapped_separately() {
        assert!(matches!(
            ApprovalEscalation::<String>::new(Vec::new(), vec![10], 0),
            Err(EscalationChainError::Chain(ChainConfigError::Empty))
        ));
        assert!(matches!(
            ApprovalEscalation::new(vec!["a".to_owned(), "a".to_owned()], vec![10], 0),
            Err(EscalationChainError::Chain(ChainConfigError::Duplicate(_)))
        ));
        assert!(matches!(
            ApprovalEscalation::new(vec!["a".to_owned()], Vec::new(), 0),
            Err(EscalationChainError::Escalation(
                EscalationConfigError::Empty
            ))
        ));
        assert!(matches!(
            ApprovalEscalation::new(vec!["a".to_owned()], vec![10, 10], 0),
            Err(EscalationChainError::Escalation(
                EscalationConfigError::NotStrictlyIncreasing
            ))
        ));
    }

    #[test]
    fn escalation_level_rises_while_waiting_on_an_approver() {
        let workflow = approval_escalation();
        assert_eq!(
            workflow.current_approver().map(String::as_str),
            Some("lead")
        );
        assert_eq!(workflow.escalation_level(100), Some(0));
        assert_eq!(workflow.escalation_level(109), Some(0));
        assert_eq!(workflow.escalation_level(110), Some(1));
        assert_eq!(workflow.escalation_level(130), Some(2));
        assert_eq!(workflow.status(), ChainStatus::Pending { index: 0 });
    }

    #[test]
    fn advancing_approval_restarts_the_escalation_timer() {
        let mut workflow = approval_escalation();
        assert_eq!(workflow.escalation_level(125), Some(1));
        assert_eq!(
            workflow.approve(&"lead".to_owned(), 125),
            ChainOutcome::Advanced { next: 1 }
        );
        assert_eq!(
            workflow.current_approver().map(String::as_str),
            Some("manager")
        );
        assert_eq!(workflow.escalation_level(125), Some(0));
        assert_eq!(workflow.escalation_level(134), Some(0));
        assert_eq!(workflow.escalation_level(135), Some(1));
    }

    #[test]
    fn approval_by_a_non_current_approver_leaves_the_timer_alone() {
        let mut workflow = approval_escalation();
        assert_eq!(
            workflow.approve(&"manager".to_owned(), 200),
            ChainOutcome::NotCurrentApprover
        );
        assert_eq!(workflow.escalation_level(200), Some(2));
        assert_eq!(workflow.status(), ChainStatus::Pending { index: 0 });
    }

    #[test]
    fn final_approval_stops_escalation_reporting() {
        let mut workflow = approval_escalation();
        assert_eq!(
            workflow.approve(&"lead".to_owned(), 105),
            ChainOutcome::Advanced { next: 1 }
        );
        assert_eq!(
            workflow.approve(&"manager".to_owned(), 140),
            ChainOutcome::Approved
        );
        assert_eq!(workflow.status(), ChainStatus::Approved);
        assert_eq!(workflow.current_approver(), None);
        assert_eq!(workflow.escalation_level(10_000), None);
        assert_eq!(
            workflow.approve(&"manager".to_owned(), 10_000),
            ChainOutcome::AlreadyFinished
        );
        assert_eq!(workflow.escalation_level(10_000), None);
    }

    #[test]
    fn rejection_stops_escalation_reporting() {
        let mut workflow = approval_escalation();
        assert_eq!(workflow.escalation_level(120), Some(1));
        assert_eq!(workflow.reject(&"lead".to_owned()), ChainOutcome::Rejected);
        assert_eq!(
            workflow.status(),
            ChainStatus::Rejected {
                by: "lead".to_owned()
            }
        );
        assert_eq!(workflow.current_approver(), None);
        assert_eq!(workflow.escalation_level(10_000), None);
    }

    #[test]
    fn rejection_by_a_non_current_approver_changes_nothing() {
        let mut workflow = approval_escalation();
        assert_eq!(
            workflow.reject(&"manager".to_owned()),
            ChainOutcome::NotCurrentApprover
        );
        assert_eq!(workflow.status(), ChainStatus::Pending { index: 0 });
        assert_eq!(workflow.escalation_level(110), Some(1));
    }
}
