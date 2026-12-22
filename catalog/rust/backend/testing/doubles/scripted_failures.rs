//! Script which calls fail so retry tests replay the same sequence.

/// A replayable script of failure decisions for a test double.
///
/// Each `should_fail` call consumes one scripted step (`true` means the
/// simulated call fails). Once the script is exhausted, every further
/// call returns the configured after-script value until `reset`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailureScript {
    script: Vec<bool>,
    after_script: bool,
    next_step: usize,
    calls_made: usize,
}

impl FailureScript {
    /// Never fail any call.
    #[must_use]
    pub fn never() -> Self {
        Self::from_script(Vec::new(), false)
    }

    /// Fail the first `failures` calls, then succeed forever.
    #[must_use]
    pub fn fail_then_succeed(failures: usize) -> Self {
        Self::from_script(vec![true; failures], false)
    }

    /// Follow `script` step by step, then return `after_script` forever.
    #[must_use]
    pub const fn from_script(script: Vec<bool>, after_script: bool) -> Self {
        Self {
            script,
            after_script,
            next_step: 0,
            calls_made: 0,
        }
    }

    /// Decide whether this simulated call fails.
    ///
    /// Consumes the next scripted step when one remains; after the
    /// script is exhausted, returns the after-script value.
    pub fn should_fail(&mut self) -> bool {
        self.calls_made = self.calls_made.saturating_add(1);
        let Some(&step) = self.script.get(self.next_step) else {
            return self.after_script;
        };
        self.next_step = self.next_step.saturating_add(1);
        step
    }

    /// Return how many `should_fail` calls have been made since reset.
    #[must_use]
    pub const fn calls_made(&self) -> usize {
        self.calls_made
    }

    /// Return how many scripted failures have not been consumed yet.
    ///
    /// The after-script value is not a scripted step, so it never
    /// contributes to this count.
    #[must_use]
    pub fn failures_remaining(&self) -> usize {
        self.script[self.next_step..]
            .iter()
            .filter(|step| **step)
            .count()
    }

    /// Restore the initial script position and zero the call count.
    pub fn reset(&mut self) {
        self.next_step = 0;
        self.calls_made = 0;
    }
}

impl Default for FailureScript {
    fn default() -> Self {
        Self::never()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fail_then_succeed_fails_exactly_the_scripted_count() {
        let mut script = FailureScript::fail_then_succeed(2);
        assert_eq!(script.failures_remaining(), 2);
        assert!(script.should_fail());
        assert!(script.should_fail());
        assert!(!script.should_fail());
        assert!(!script.should_fail());
        assert_eq!(script.calls_made(), 4);
        assert_eq!(script.failures_remaining(), 0);
    }

    #[test]
    fn zero_failures_succeeds_from_the_first_call() {
        let mut script = FailureScript::fail_then_succeed(0);
        assert_eq!(script.failures_remaining(), 0);
        assert!(!script.should_fail());
        assert_eq!(script.calls_made(), 1);
    }

    #[test]
    fn from_script_replays_the_given_pattern() {
        let mut script = FailureScript::from_script(vec![true, false, true], false);
        assert_eq!(script.failures_remaining(), 2);
        assert!(script.should_fail());
        assert_eq!(script.failures_remaining(), 1);
        assert!(!script.should_fail());
        assert_eq!(script.failures_remaining(), 1);
        assert!(script.should_fail());
        assert_eq!(script.failures_remaining(), 0);
        assert!(!script.should_fail());
        assert_eq!(script.calls_made(), 4);
    }

    #[test]
    fn after_script_true_keeps_failing_when_exhausted() {
        let mut script = FailureScript::from_script(vec![false], true);
        assert!(!script.should_fail());
        assert!(script.should_fail());
        assert!(script.should_fail());
        assert_eq!(script.calls_made(), 3);
        assert_eq!(script.failures_remaining(), 0);
    }

    #[test]
    fn empty_script_returns_after_script_from_the_first_call() {
        let mut succeeding = FailureScript::from_script(Vec::new(), false);
        assert!(!succeeding.should_fail());
        let mut failing = FailureScript::from_script(Vec::new(), true);
        assert!(failing.should_fail());
        assert_eq!(failing.failures_remaining(), 0);
    }

    #[test]
    fn reset_replays_the_script_and_zeroes_calls() {
        let mut script = FailureScript::from_script(vec![true, false], true);
        assert!(script.should_fail());
        assert!(!script.should_fail());
        assert!(script.should_fail());
        assert_eq!(script.calls_made(), 3);

        script.reset();
        assert_eq!(script.calls_made(), 0);
        assert_eq!(script.failures_remaining(), 1);
        assert!(script.should_fail());
        assert!(!script.should_fail());
        assert!(script.should_fail());
        assert_eq!(script.calls_made(), 3);
    }

    #[test]
    fn never_and_default_never_fail() {
        let mut script = FailureScript::never();
        assert!(!script.should_fail());
        assert!(!script.should_fail());
        assert_eq!(script.failures_remaining(), 0);
        let mut by_default = FailureScript::default();
        assert!(!by_default.should_fail());
        assert_eq!(by_default.calls_made(), 1);
    }

    #[test]
    fn reset_on_fresh_script_is_a_no_op() {
        let mut script = FailureScript::fail_then_succeed(1);
        script.reset();
        assert_eq!(script.calls_made(), 0);
        assert_eq!(script.failures_remaining(), 1);
        assert!(script.should_fail());
        assert!(!script.should_fail());
    }
}
