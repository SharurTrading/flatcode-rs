//! Decide whether a journal segment should rotate before the next record.

use std::fmt;

/// Rotation policy configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroMaxSegmentBytes;

impl fmt::Display for ZeroMaxSegmentBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("max segment bytes must be positive")
    }
}

impl std::error::Error for ZeroMaxSegmentBytes {}

/// Size and age limits for one journal segment.
///
/// A `max_segment_age_ticks` of zero disables age-based rotation; size
/// rotation still applies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentRotationPolicy {
    max_segment_bytes: u64,
    max_segment_age_ticks: u64,
}

impl SegmentRotationPolicy {
    /// Create a policy from size and age limits.
    ///
    /// # Errors
    /// Returns an error if `max_segment_bytes` is zero.
    pub const fn new(
        max_segment_bytes: u64,
        max_segment_age_ticks: u64,
    ) -> Result<Self, ZeroMaxSegmentBytes> {
        if max_segment_bytes == 0 {
            return Err(ZeroMaxSegmentBytes);
        }
        Ok(Self {
            max_segment_bytes,
            max_segment_age_ticks,
        })
    }

    /// Return the maximum segment size in bytes.
    #[must_use]
    pub const fn max_segment_bytes(&self) -> u64 {
        self.max_segment_bytes
    }

    /// Return the maximum segment age in ticks; zero disables it.
    #[must_use]
    pub const fn max_segment_age_ticks(&self) -> u64 {
        self.max_segment_age_ticks
    }

    /// Return whether to rotate before writing the next record.
    ///
    /// An empty segment never rotates, so a record larger than the size
    /// limit is written alone into the empty segment. Otherwise rotation
    /// triggers when the record would push the segment past the size
    /// limit (overflow counts as past the limit), or when age rotation
    /// is enabled and the segment has reached the age limit. A `now_tick`
    /// before `opened_at_tick` counts as zero age.
    #[must_use]
    pub const fn should_rotate(
        &self,
        current_segment_bytes: u64,
        next_record_bytes: u64,
        opened_at_tick: u64,
        now_tick: u64,
    ) -> bool {
        if current_segment_bytes == 0 {
            return false;
        }
        let over_size = match current_segment_bytes.checked_add(next_record_bytes) {
            Some(total) => total > self.max_segment_bytes,
            None => true,
        };
        if over_size {
            return true;
        }
        if self.max_segment_age_ticks == 0 {
            return false;
        }
        now_tick.saturating_sub(opened_at_tick) >= self.max_segment_age_ticks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_max_segment_bytes_but_allows_zero_age() {
        assert!(matches!(
            SegmentRotationPolicy::new(0, 10),
            Err(ZeroMaxSegmentBytes)
        ));
        let policy = SegmentRotationPolicy::new(10, 0).expect("zero age disables age rotation");
        assert_eq!(policy.max_segment_bytes(), 10);
        assert_eq!(policy.max_segment_age_ticks(), 0);
    }

    #[test]
    fn empty_segment_never_rotates_even_for_oversized_record() {
        let policy = SegmentRotationPolicy::new(10, 5).expect("valid policy");
        assert!(!policy.should_rotate(0, 11, 0, 100));
        assert!(!policy.should_rotate(0, u64::MAX, 0, u64::MAX));
    }

    #[test]
    fn record_that_exactly_fills_segment_does_not_rotate() {
        let policy = SegmentRotationPolicy::new(10, 0).expect("valid policy");
        assert!(!policy.should_rotate(6, 4, 0, 0));
        assert!(!policy.should_rotate(10, 0, 0, 0));
    }

    #[test]
    fn record_one_byte_past_limit_rotates() {
        let policy = SegmentRotationPolicy::new(10, 0).expect("valid policy");
        assert!(policy.should_rotate(6, 5, 0, 0));
        assert!(policy.should_rotate(10, 1, 0, 0));
    }

    #[test]
    fn overflowing_size_sum_rotates() {
        let policy = SegmentRotationPolicy::new(u64::MAX, 0).expect("valid policy");
        assert!(policy.should_rotate(u64::MAX, 1, 0, 0));
        assert!(!policy.should_rotate(u64::MAX, 0, 0, 0));
    }

    #[test]
    fn age_rotation_triggers_at_limit_when_enabled() {
        let policy = SegmentRotationPolicy::new(100, 10).expect("valid policy");
        assert!(!policy.should_rotate(1, 1, 5, 14));
        assert!(policy.should_rotate(1, 1, 5, 15));
        assert!(policy.should_rotate(1, 1, 5, 50));
    }

    #[test]
    fn disabled_age_and_clock_before_open_never_rotate_by_age() {
        let no_age = SegmentRotationPolicy::new(100, 0).expect("valid policy");
        assert!(!no_age.should_rotate(1, 1, 0, u64::MAX));
        let policy = SegmentRotationPolicy::new(100, 10).expect("valid policy");
        assert!(!policy.should_rotate(1, 1, 50, 5));
    }
}
