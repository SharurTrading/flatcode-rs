//! Time-based escalation levels against caller-supplied clock ticks.

use std::fmt;

/// Invalid escalation threshold configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EscalationConfigError {
    /// At least one escalation threshold is required.
    Empty,
    /// Thresholds must strictly increase.
    NotStrictlyIncreasing,
}

impl fmt::Display for EscalationConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("escalation thresholds must not be empty"),
            Self::NotStrictlyIncreasing => {
                formatter.write_str("escalation thresholds must strictly increase")
            }
        }
    }
}

impl std::error::Error for EscalationConfigError {}

/// Tracks how many escalation thresholds an armed timer has crossed.
///
/// Level 0 means armed but below the first threshold. A threshold of 0
/// is crossed immediately when the timer starts.
#[derive(Debug)]
pub struct TimeoutEscalation {
    level_after_ticks: Vec<u64>,
    armed_since: Option<u64>,
}

impl TimeoutEscalation {
    /// Creates a disarmed escalation with strictly increasing thresholds.
    ///
    /// # Errors
    /// Returns an error if there are no thresholds or they do not
    /// strictly increase.
    pub fn new(level_after_ticks: Vec<u64>) -> Result<Self, EscalationConfigError> {
        if level_after_ticks.is_empty() {
            return Err(EscalationConfigError::Empty);
        }
        if level_after_ticks.windows(2).any(|pair| pair[1] <= pair[0]) {
            return Err(EscalationConfigError::NotStrictlyIncreasing);
        }
        Ok(Self {
            level_after_ticks,
            armed_since: None,
        })
    }

    /// Arms the timer at `now_tick`, restarting elapsed time if armed.
    pub fn start(&mut self, now_tick: u64) {
        self.armed_since = Some(now_tick);
    }

    /// Disarms the timer; levels and elapsed time stop being reported.
    pub fn acknowledge(&mut self) {
        self.armed_since = None;
    }

    /// Returns whether the timer is currently armed.
    #[must_use]
    pub fn is_armed(&self) -> bool {
        self.armed_since.is_some()
    }

    /// Returns ticks since arming, or `None` when disarmed.
    ///
    /// A `now_tick` before the arming tick reads as zero elapsed.
    #[must_use]
    pub fn elapsed(&self, now_tick: u64) -> Option<u64> {
        self.armed_since
            .map(|armed_since| now_tick.saturating_sub(armed_since))
    }

    /// Returns how many thresholds have been crossed, or `None` unarmed.
    ///
    /// A threshold counts once elapsed time reaches it exactly.
    #[must_use]
    pub fn level(&self, now_tick: u64) -> Option<usize> {
        let elapsed = self.elapsed(now_tick)?;
        Some(
            self.level_after_ticks
                .partition_point(|&threshold| threshold <= elapsed),
        )
    }

    /// Returns the absolute tick of the next threshold, if one remains.
    ///
    /// The result saturates at `u64::MAX`. It is `None` when disarmed
    /// or when every threshold has been crossed at `now_tick`.
    #[must_use]
    pub fn next_level_at(&self, now_tick: u64) -> Option<u64> {
        let armed_since = self.armed_since?;
        let level = self.level(now_tick)?;
        self.level_after_ticks
            .get(level)
            .map(|&threshold| armed_since.saturating_add(threshold))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn escalation() -> TimeoutEscalation {
        TimeoutEscalation::new(vec![10, 30, 60]).expect("increasing thresholds")
    }

    #[test]
    fn rejects_empty_thresholds() {
        assert!(matches!(
            TimeoutEscalation::new(Vec::new()),
            Err(EscalationConfigError::Empty)
        ));
    }

    #[test]
    fn rejects_thresholds_that_do_not_strictly_increase() {
        assert!(matches!(
            TimeoutEscalation::new(vec![10, 10]),
            Err(EscalationConfigError::NotStrictlyIncreasing)
        ));
        assert!(matches!(
            TimeoutEscalation::new(vec![30, 10]),
            Err(EscalationConfigError::NotStrictlyIncreasing)
        ));
        assert!(TimeoutEscalation::new(vec![10]).is_ok());
    }

    #[test]
    fn unarmed_escalation_reports_nothing() {
        let escalation = escalation();
        assert!(!escalation.is_armed());
        assert_eq!(escalation.elapsed(500), None);
        assert_eq!(escalation.level(500), None);
        assert_eq!(escalation.next_level_at(500), None);
    }

    #[test]
    fn level_counts_thresholds_reached_exactly() {
        let mut escalation = escalation();
        escalation.start(100);
        assert!(escalation.is_armed());
        assert_eq!(escalation.elapsed(109), Some(9));
        assert_eq!(escalation.level(109), Some(0));
        assert_eq!(escalation.level(110), Some(1));
        assert_eq!(escalation.level(129), Some(1));
        assert_eq!(escalation.level(130), Some(2));
        assert_eq!(escalation.level(160), Some(3));
        assert_eq!(escalation.level(10_000), Some(3));
    }

    #[test]
    fn next_level_at_tracks_the_upcoming_threshold() {
        let mut escalation = escalation();
        escalation.start(100);
        assert_eq!(escalation.next_level_at(100), Some(110));
        assert_eq!(escalation.next_level_at(110), Some(130));
        assert_eq!(escalation.next_level_at(159), Some(160));
        assert_eq!(escalation.next_level_at(160), None);
    }

    #[test]
    fn restarting_rearms_and_acknowledge_disarms() {
        let mut escalation = escalation();
        escalation.start(100);
        assert_eq!(escalation.level(140), Some(2));
        escalation.start(200);
        assert_eq!(escalation.elapsed(205), Some(5));
        assert_eq!(escalation.level(205), Some(0));
        assert_eq!(escalation.next_level_at(205), Some(210));
        escalation.acknowledge();
        assert!(!escalation.is_armed());
        assert_eq!(escalation.level(500), None);
        assert_eq!(escalation.elapsed(500), None);
    }

    #[test]
    fn zero_threshold_and_early_now_are_handled() {
        let mut escalation = TimeoutEscalation::new(vec![0, 10]).expect("increasing thresholds");
        escalation.start(50);
        assert_eq!(escalation.level(50), Some(1));
        assert_eq!(escalation.next_level_at(50), Some(60));
        assert_eq!(escalation.elapsed(40), Some(0));
        assert_eq!(escalation.level(40), Some(1));
    }
}
