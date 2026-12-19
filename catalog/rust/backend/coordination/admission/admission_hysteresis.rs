//! Admission control with separate closing and reopening thresholds.
/// Remembers whether new work is admitted between two load thresholds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdmissionHysteresis {
    low: u64,
    high: u64,
    open: bool,
}
impl AdmissionHysteresis {
    /// Starts open; requires a strictly lower reopening threshold.
    #[must_use]
    pub fn new(low: u64, high: u64) -> Option<Self> {
        (low < high).then_some(Self {
            low,
            high,
            open: true,
        })
    }
    /// Updates admission state. Closes at or above high and reopens at or
    /// below low.
    pub fn observe(&mut self, load: u64) -> bool {
        if load >= self.high {
            self.open = false;
        } else if load <= self.low {
            self.open = true;
        }
        self.open
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn admission_remains_closed_inside_hysteresis_band() {
        let mut gate = AdmissionHysteresis::new(3, 7).expect("ordered thresholds");
        assert!(gate.observe(5));
        assert!(!gate.observe(7));
        assert!(!gate.observe(5));
        assert!(gate.observe(3));
        assert!(gate.observe(5));
    }
    #[test]
    fn handles_extreme_thresholds() {
        let mut gate = AdmissionHysteresis::new(0, u64::MAX).expect("ordered thresholds");
        assert!(!gate.observe(u64::MAX));
        assert!(gate.observe(0));
    }
    #[test]
    fn rejects_equal_or_inverted_thresholds() {
        assert_eq!(AdmissionHysteresis::new(3, 3), None);
        assert_eq!(AdmissionHysteresis::new(4, 3), None);
    }
}
