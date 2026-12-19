//! Bounded sequential form navigation with explicit validation.
use std::num::NonZeroUsize;
/// Position within a fixed, nonempty workflow.
#[derive(Debug)]
pub struct WizardProgress {
    index: usize,
    steps: NonZeroUsize,
}
/// Outcome of attempting to advance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdvanceStep {
    /// Validation did not succeed.
    Blocked,
    /// Activated the next step.
    Advanced,
    /// Final step was validated.
    Completed,
}
impl WizardProgress {
    /// Starts at the first step.
    #[must_use]
    pub const fn new(steps: NonZeroUsize) -> Self {
        Self { index: 0, steps }
    }
    /// Current zero-based step.
    #[must_use]
    pub const fn index(&self) -> usize {
        self.index
    }
    /// Total steps.
    #[must_use]
    pub const fn steps(&self) -> NonZeroUsize {
        self.steps
    }
    /// Moves only when current validation succeeds.
    pub fn advance(&mut self, valid: bool) -> AdvanceStep {
        if !valid {
            return AdvanceStep::Blocked;
        }
        let next = self.index.saturating_add(1);
        if next == self.steps.get() {
            AdvanceStep::Completed
        } else {
            self.index = next;
            AdvanceStep::Advanced
        }
    }
    /// Returns to the preceding step if available.
    pub fn retreat(&mut self) -> bool {
        let Some(previous) = self.index.checked_sub(1) else {
            return false;
        };
        self.index = previous;
        true
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validation_blocks_advancement_and_finish_keeps_current_step() {
        let mut wizard = WizardProgress::new(NonZeroUsize::new(2).unwrap());
        assert_eq!(wizard.advance(false), AdvanceStep::Blocked);
        assert_eq!(wizard.index(), 0);
        assert!(!wizard.retreat());
        assert_eq!(wizard.advance(true), AdvanceStep::Advanced);
        assert_eq!(wizard.advance(true), AdvanceStep::Completed);
        assert_eq!(wizard.index(), 1);
        assert!(wizard.retreat());
        assert_eq!(wizard.index(), 0);
    }
}
