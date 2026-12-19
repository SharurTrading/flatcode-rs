//! Manual retries for one step with exact attempt identity.
use std::num::NonZeroU64;

/// Step lifecycle and remaining retry eligibility.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StepOutcome {
    /// No attempt active and a retry is available.
    Ready,
    /// Active attempt number.
    Running(NonZeroU64),
    /// An attempt succeeded.
    Succeeded,
    /// Final attempt failed.
    Exhausted,
}

/// Tracks one logical step's attempts until success or exhaustion.
#[derive(Debug)]
pub struct WorkflowRetryState {
    maximum: NonZeroU64,
    used: u64,
    outcome: StepOutcome,
}
impl WorkflowRetryState {
    /// Creates a ready step with a positive attempt cap.
    #[must_use]
    pub fn new(maximum: NonZeroU64) -> Self {
        Self {
            maximum,
            used: 0,
            outcome: StepOutcome::Ready,
        }
    }
    /// Starts one available attempt, returning its unique local identity.
    pub fn begin(&mut self) -> Option<NonZeroU64> {
        if self.outcome != StepOutcome::Ready {
            return None;
        }
        let attempt = NonZeroU64::new(self.used.checked_add(1)?)?;
        self.used = attempt.get();
        self.outcome = StepOutcome::Running(attempt);
        Some(attempt)
    }
    /// Completes only the active attempt. Failure reopens admission when
    /// attempts remain; success and exhaustion are terminal.
    pub fn finish(&mut self, attempt: NonZeroU64, success: bool) -> bool {
        if self.outcome != StepOutcome::Running(attempt) {
            return false;
        }
        self.outcome = if success {
            StepOutcome::Succeeded
        } else if self.used == self.maximum.get() {
            StepOutcome::Exhausted
        } else {
            StepOutcome::Ready
        };
        true
    }
    /// Returns the current step outcome.
    #[must_use]
    pub fn outcome(&self) -> StepOutcome {
        self.outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn failure_can_retry_but_old_result_cannot_complete_new_attempt() {
        let mut state = WorkflowRetryState::new(NonZeroU64::new(2).expect("positive"));
        let first = state.begin().expect("first attempt");
        assert_eq!(state.begin(), None);
        assert!(state.finish(first, false));
        let second = state.begin().expect("second attempt");
        assert!(!state.finish(first, true));
        assert_eq!(state.outcome(), StepOutcome::Running(second));
        assert!(state.finish(second, true));
        assert_eq!(state.outcome(), StepOutcome::Succeeded);
        assert_eq!(state.begin(), None);
    }
    #[test]
    fn final_failed_attempt_is_terminal() {
        let mut state = WorkflowRetryState::new(NonZeroU64::MIN);
        let attempt = state.begin().expect("first attempt");
        assert!(state.finish(attempt, false));
        assert_eq!(state.outcome(), StepOutcome::Exhausted);
        assert_eq!(state.begin(), None);
        assert!(!state.finish(attempt, true));
    }
    #[test]
    fn completion_without_active_attempt_is_rejected() {
        let mut state = WorkflowRetryState::new(NonZeroU64::MIN);
        assert!(!state.finish(NonZeroU64::MIN, true));
        assert_eq!(state.outcome(), StepOutcome::Ready);
    }
}
