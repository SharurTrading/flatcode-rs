//! Approximate access-frequency sketch for cache admission decisions.

use std::fmt;

/// Why a [`FrequencySketch`] could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SketchConfigError {
    /// A sketch needs at least one counter.
    ZeroCounters,
    /// The requested counter storage could not be reserved.
    CapacityUnavailable,
}

impl fmt::Display for SketchConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCounters => {
                formatter.write_str("frequency sketch needs at least one counter")
            }
            Self::CapacityUnavailable => {
                formatter.write_str("frequency counters cannot be reserved")
            }
        }
    }
}

impl std::error::Error for SketchConfigError {}

/// Fixed counters over caller-supplied hashes, with periodic halving decay.
///
/// The caller supplies a well-distributed hash per key, as with a bloom
/// filter: this sketch stores no keys and cannot tell two keys apart when
/// their hashes land on the same counter, so estimates are upper bounds
/// that collisions only inflate. Each counter saturates at 255. When a
/// nonzero reset threshold is set, reaching it halves every counter and
/// the record total, so recent accesses outweigh old ones.
///
/// ```
/// use app_components::frequency_admission::FrequencySketch;
/// let mut sketch = FrequencySketch::new(16, 0)?;
/// sketch.record(42);
/// sketch.record(42);
/// assert_eq!(sketch.estimate(42), 2);
/// assert!(sketch.should_admit(42, 7));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct FrequencySketch {
    counters: Vec<u8>,
    reset_threshold: u64,
    total_records: u64,
}

impl FrequencySketch {
    /// Creates a sketch with `counter_count` zeroed counters.
    ///
    /// A `reset_threshold` of 0 disables decay; otherwise every time the
    /// record total reaches the threshold all counters and the total halve.
    ///
    /// # Errors
    /// Returns [`SketchConfigError::ZeroCounters`] when `counter_count`
    /// is zero, or [`SketchConfigError::CapacityUnavailable`] when the
    /// requested counter storage cannot be reserved.
    pub fn new(counter_count: usize, reset_threshold: u64) -> Result<Self, SketchConfigError> {
        if counter_count == 0 {
            return Err(SketchConfigError::ZeroCounters);
        }
        let mut counters = Vec::new();
        counters
            .try_reserve_exact(counter_count)
            .map_err(|_| SketchConfigError::CapacityUnavailable)?;
        counters.resize(counter_count, 0);
        Ok(Self {
            counters,
            reset_threshold,
            total_records: 0,
        })
    }

    /// Records one access for `hash`, decaying when the threshold is reached.
    pub fn record(&mut self, hash: u64) {
        let index = self.counter_index(hash);
        if let Some(counter) = self.counters.get_mut(index) {
            *counter = counter.saturating_add(1);
        }
        self.total_records = self.total_records.saturating_add(1);
        if self.reset_threshold > 0 && self.total_records >= self.reset_threshold {
            for counter in &mut self.counters {
                *counter = counter.wrapping_shr(1);
            }
            self.total_records = self.total_records.wrapping_shr(1);
        }
    }

    /// Estimates past accesses for `hash`; collisions inflate the estimate.
    #[must_use]
    pub fn estimate(&self, hash: u64) -> u8 {
        self.counters
            .get(self.counter_index(hash))
            .copied()
            .unwrap_or(0)
    }

    /// Admits a candidate over a victim only when it looks strictly hotter.
    #[must_use]
    pub fn should_admit(&self, candidate_hash: u64, victim_hash: u64) -> bool {
        self.estimate(candidate_hash) > self.estimate(victim_hash)
    }

    /// Returns how many counters the sketch holds.
    #[must_use]
    pub fn counter_count(&self) -> usize {
        self.counters.len()
    }

    /// Returns records since construction, halved by each decay.
    #[must_use]
    pub const fn total_records(&self) -> u64 {
        self.total_records
    }

    fn counter_index(&self, hash: u64) -> usize {
        let len = u64::try_from(self.counters.len()).unwrap_or(u64::MAX);
        let offset = hash.checked_rem(len).unwrap_or(0);
        usize::try_from(offset).unwrap_or(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_counters_are_rejected() {
        assert_eq!(
            FrequencySketch::new(0, 10).map(|sketch| sketch.counter_count()),
            Err(SketchConfigError::ZeroCounters)
        );
        let sketch = FrequencySketch::new(4, 0).expect("positive counters");
        assert_eq!(sketch.counter_count(), 4);
        assert_eq!(sketch.total_records(), 0);
        assert_eq!(sketch.estimate(9), 0);
    }

    #[test]
    fn rejects_unrepresentable_counter_capacity() {
        let first_impossible = isize::MAX.unsigned_abs().saturating_add(1);
        for capacity in [first_impossible, usize::MAX] {
            assert!(matches!(
                FrequencySketch::new(capacity, 0),
                Err(SketchConfigError::CapacityUnavailable)
            ));
        }
    }

    fn sketch(counter_count: usize, reset_threshold: u64) -> FrequencySketch {
        FrequencySketch::new(counter_count, reset_threshold).expect("valid sketch")
    }

    #[test]
    fn records_increment_only_the_hashed_counter() {
        let mut counts = sketch(8, 0);
        counts.record(3);
        counts.record(3);
        counts.record(11);
        assert_eq!(counts.estimate(3), 3);
        assert_eq!(counts.estimate(11), 3);
        assert_eq!(counts.estimate(4), 0);
        assert_eq!(counts.total_records(), 3);
    }

    #[test]
    fn counters_saturate_at_255_without_decay() {
        let mut counts = sketch(2, 0);
        for _ in 0..300 {
            counts.record(0);
        }
        assert_eq!(counts.estimate(0), 255);
        assert_eq!(counts.total_records(), 300);
    }

    #[test]
    fn reaching_the_threshold_halves_counters_and_total() {
        let mut counts = sketch(4, 4);
        counts.record(1);
        counts.record(1);
        counts.record(2);
        assert_eq!(counts.estimate(1), 2);
        counts.record(2);
        assert_eq!(counts.estimate(1), 1);
        assert_eq!(counts.estimate(2), 1);
        assert_eq!(counts.total_records(), 2);
        counts.record(1);
        counts.record(1);
        assert_eq!(counts.estimate(1), 1);
        assert_eq!(counts.estimate(2), 0);
        assert_eq!(counts.total_records(), 2);
    }

    #[test]
    fn admission_requires_a_strictly_hotter_candidate() {
        let mut counts = sketch(16, 0);
        counts.record(5);
        counts.record(5);
        counts.record(6);
        assert!(counts.should_admit(5, 6));
        assert!(!counts.should_admit(6, 5));
        assert!(!counts.should_admit(6, 6));
        assert!(!counts.should_admit(7, 6));
    }

    #[test]
    fn hashes_wrap_onto_counters_by_remainder() {
        let mut counts = sketch(3, 0);
        counts.record(u64::MAX);
        assert_eq!(counts.estimate(u64::MAX), 1);
        assert_eq!(counts.estimate(0), 1);
        assert_eq!(counts.estimate(3), 1);
        assert_eq!(counts.estimate(1), 0);
    }
}
