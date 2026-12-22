//! Detect rapid up/down flapping from recorded state transitions.

use std::collections::VecDeque;
use std::fmt;

/// Invalid flap detector configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlapConfigError {
    /// The transition threshold must be positive.
    ZeroThreshold,
    /// The window must be positive.
    ZeroWindow,
}

impl fmt::Display for FlapConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroThreshold => formatter.write_str("transition threshold must be positive"),
            Self::ZeroWindow => formatter.write_str("flap window must be positive"),
        }
    }
}

impl std::error::Error for FlapConfigError {}

/// Counts state transitions inside a trailing window.
///
/// Ticks are assumed nondecreasing; saturating arithmetic means an early
/// tick evicts nothing rather than misbehaving. A transition exactly
/// `window_ticks` old no longer counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlapDetector {
    transition_threshold: usize,
    window_ticks: u64,
    transition_ticks: VecDeque<u64>,
    current_is_up: Option<bool>,
}

impl FlapDetector {
    /// Creates a detector with no recorded state.
    ///
    /// # Errors
    /// Returns an error if the threshold or window is zero.
    pub fn new(transition_threshold: usize, window_ticks: u64) -> Result<Self, FlapConfigError> {
        if transition_threshold == 0 {
            return Err(FlapConfigError::ZeroThreshold);
        }
        if window_ticks == 0 {
            return Err(FlapConfigError::ZeroWindow);
        }
        Ok(Self {
            transition_threshold,
            window_ticks,
            transition_ticks: VecDeque::new(),
            current_is_up: None,
        })
    }

    /// Records an observed state; only an actual change counts as a transition.
    ///
    /// The first record sets the state without counting a transition.
    pub fn record(&mut self, is_up: bool, now_tick: u64) {
        match self.current_is_up {
            None => self.current_is_up = Some(is_up),
            Some(current) if current != is_up => {
                self.current_is_up = Some(is_up);
                self.transition_ticks.push_back(now_tick);
            }
            Some(_) => {}
        }
    }

    /// Evicts expired transitions and reports whether flapping is detected.
    pub fn is_flapping(&mut self, now_tick: u64) -> bool {
        self.transitions_in_window(now_tick) >= self.transition_threshold
    }

    /// Evicts expired transitions and counts those left in the window.
    pub fn transitions_in_window(&mut self, now_tick: u64) -> usize {
        // No cutoff exists before one full window has elapsed since tick 0.
        if let Some(cutoff_tick) = now_tick.checked_sub(self.window_ticks) {
            while self
                .transition_ticks
                .front()
                .is_some_and(|tick| *tick <= cutoff_tick)
            {
                self.transition_ticks.pop_front();
            }
        }
        self.transition_ticks.len()
    }

    /// Returns the last recorded state, or `None` before any record.
    #[must_use]
    pub const fn current_is_up(&self) -> Option<bool> {
        self.current_is_up
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_threshold_or_window() {
        assert_eq!(
            FlapDetector::new(0, 10),
            Err(FlapConfigError::ZeroThreshold)
        );
        assert_eq!(FlapDetector::new(2, 0), Err(FlapConfigError::ZeroWindow));
    }

    #[test]
    fn first_record_sets_state_without_a_transition() {
        let mut detector = FlapDetector::new(1, 10).expect("valid config");
        assert_eq!(detector.current_is_up(), None);
        detector.record(true, 0);
        assert_eq!(detector.current_is_up(), Some(true));
        assert_eq!(detector.transitions_in_window(0), 0);
        assert!(!detector.is_flapping(0));
    }

    #[test]
    fn repeated_same_state_counts_no_transitions() {
        let mut detector = FlapDetector::new(1, 10).expect("valid config");
        detector.record(true, 0);
        detector.record(true, 1);
        detector.record(true, 2);
        assert_eq!(detector.transitions_in_window(2), 0);
        assert!(!detector.is_flapping(2));
    }

    #[test]
    fn threshold_transitions_in_window_mean_flapping() {
        let mut detector = FlapDetector::new(3, 10).expect("valid config");
        detector.record(true, 0);
        detector.record(false, 1);
        detector.record(true, 2);
        assert!(!detector.is_flapping(2));
        detector.record(false, 3);
        assert_eq!(detector.transitions_in_window(3), 3);
        assert!(detector.is_flapping(3));
        assert_eq!(detector.current_is_up(), Some(false));
    }

    #[test]
    fn transition_exactly_window_old_no_longer_counts() {
        let mut detector = FlapDetector::new(1, 10).expect("valid config");
        detector.record(true, 0);
        detector.record(false, 5);
        assert!(detector.is_flapping(14));
        assert!(!detector.is_flapping(15));
        assert_eq!(detector.transitions_in_window(15), 0);
    }

    #[test]
    fn flapping_stops_once_transitions_age_out() {
        let mut detector = FlapDetector::new(2, 10).expect("valid config");
        detector.record(true, 0);
        detector.record(false, 1);
        detector.record(true, 2);
        assert!(detector.is_flapping(2));
        // By tick 12 both transitions are at least 10 ticks old.
        assert!(!detector.is_flapping(12));
        assert_eq!(detector.current_is_up(), Some(true));
    }
}
