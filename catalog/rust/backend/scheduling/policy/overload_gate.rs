//! Admission hysteresis using distinct high and low occupancy watermarks.

/// Invalid hysteresis bounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidWatermarks;

/// Maintains an admission decision that resists oscillation near capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OverloadGate {
    low: usize,
    high: usize,
    overloaded: bool,
}

impl OverloadGate {
    /// Creates a gate initially open, requiring a low bound strictly below high.
    ///
    /// # Errors
    /// Returns an error if the thresholds overlap or are reversed.
    pub fn new(low: usize, high: usize) -> Result<Self, InvalidWatermarks> {
        if low >= high {
            return Err(InvalidWatermarks);
        }
        Ok(Self {
            low,
            high,
            overloaded: false,
        })
    }

    /// Observes occupancy and returns whether new work is currently admitted.
    ///
    /// Reaching high closes the gate; reaching low reopens it. Intermediate
    /// samples retain the prior state.
    pub fn observe(&mut self, occupancy: usize) -> bool {
        if occupancy >= self.high {
            self.overloaded = true;
        } else if occupancy <= self.low {
            self.overloaded = false;
        }
        !self.overloaded
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_watermarks() {
        assert_eq!(OverloadGate::new(4, 4), Err(InvalidWatermarks));
        assert_eq!(OverloadGate::new(5, 4), Err(InvalidWatermarks));
    }

    #[test]
    fn closes_at_high_watermark_and_reopens_at_low_watermark() {
        let mut gate = OverloadGate::new(2, 5).expect("low watermark is below high watermark");
        assert!(gate.observe(4));
        assert!(!gate.observe(5));
        for occupancy in [4, 3, usize::MAX, 4] {
            assert!(!gate.observe(occupancy));
        }
        assert!(gate.observe(2));
        assert!(gate.observe(4));
        assert!(!gate.observe(6));
        assert!(gate.observe(0));
    }
}
