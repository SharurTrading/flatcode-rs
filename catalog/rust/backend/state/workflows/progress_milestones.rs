//! Track one-time notification of monotone progress thresholds.
use std::collections::BTreeSet;

/// Pending notification thresholds and last reported progress.
#[derive(Debug)]
pub struct ProgressMilestones {
    pending: BTreeSet<u64>,
    previous: Option<u64>,
}
impl ProgressMilestones {
    /// Starts before the first progress observation.
    #[must_use]
    pub fn new(thresholds: BTreeSet<u64>) -> Self {
        Self {
            pending: thresholds,
            previous: None,
        }
    }
    /// Returns newly crossed thresholds in ascending order. A regression
    /// returns `None` without consuming thresholds.
    pub fn advance(&mut self, progress: u64) -> Option<Vec<u64>> {
        if self.previous.is_some_and(|previous| progress < previous) {
            return None;
        }
        self.previous = Some(progress);
        let crossed = self.pending.extract_if(..=progress, |_| true).collect();
        Some(crossed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_all_crossed_thresholds_in_order_once() {
        let mut milestones = ProgressMilestones::new(BTreeSet::from([10, 20, 30]));
        assert_eq!(milestones.advance(25), Some(vec![10, 20]));
        assert_eq!(milestones.advance(25), Some(vec![]));
        assert_eq!(milestones.advance(30), Some(vec![30]));
    }
    #[test]
    fn includes_zero_and_maximum_thresholds() {
        let mut milestones = ProgressMilestones::new(BTreeSet::from([0, u64::MAX]));
        assert_eq!(milestones.advance(0), Some(vec![0]));
        assert_eq!(milestones.advance(u64::MAX), Some(vec![u64::MAX]));
    }
    #[test]
    fn regression_does_not_reset_reported_or_pending_thresholds() {
        let mut milestones = ProgressMilestones::new(BTreeSet::from([1, 3]));
        assert_eq!(milestones.advance(2), Some(vec![1]));
        assert_eq!(milestones.advance(1), None);
        assert_eq!(milestones.advance(3), Some(vec![3]));
    }
}
