//! Decide when accumulated appends justify taking a snapshot.

use std::error::Error;
use std::fmt;

/// Every trigger dimension was disabled, so a snapshot could never fire.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoTriggerEnabled;

impl fmt::Display for NoTriggerEnabled {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("at least one snapshot trigger dimension must be non-zero")
    }
}

impl Error for NoTriggerEnabled {}

/// Accumulates events, bytes and elapsed ticks since the last snapshot.
///
/// Each non-zero threshold arms one dimension; a zero threshold disables it. The tick
/// dimension measures from a baseline tick: the tick of the first `record_append` after
/// construction or `mark_snapshot`, so an idle trigger with nothing appended never fires.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapshotTrigger {
    every_events: u64,
    every_bytes: u64,
    every_ticks: u64,
    pending_events: u64,
    pending_bytes: u64,
    baseline_tick: Option<u64>,
}

impl SnapshotTrigger {
    /// Creates a trigger from per-dimension thresholds; zero disables a dimension.
    ///
    /// # Errors
    ///
    /// Returns [`NoTriggerEnabled`] when all three thresholds are zero.
    pub fn new(
        every_events: u64,
        every_bytes: u64,
        every_ticks: u64,
    ) -> Result<Self, NoTriggerEnabled> {
        if every_events == 0 && every_bytes == 0 && every_ticks == 0 {
            return Err(NoTriggerEnabled);
        }
        Ok(Self {
            every_events,
            every_bytes,
            every_ticks,
            pending_events: 0,
            pending_bytes: 0,
            baseline_tick: None,
        })
    }

    /// Accumulates one append; the first append sets the tick baseline.
    pub fn record_append(&mut self, events: u64, bytes: u64, now_tick: u64) {
        if self.baseline_tick.is_none() {
            self.baseline_tick = Some(now_tick);
        }
        self.pending_events = self.pending_events.saturating_add(events);
        self.pending_bytes = self.pending_bytes.saturating_add(bytes);
    }

    /// Returns whether any enabled dimension has reached its threshold.
    ///
    /// The tick dimension compares `now_tick` against the baseline; a tick before the
    /// baseline counts as no elapsed time. With ticks enabled but nothing appended
    /// since the last snapshot, the result is `false`.
    #[must_use]
    pub fn should_snapshot(&self, now_tick: u64) -> bool {
        if self.every_events > 0 && self.pending_events >= self.every_events {
            return true;
        }
        if self.every_bytes > 0 && self.pending_bytes >= self.every_bytes {
            return true;
        }
        self.every_ticks > 0
            && self
                .baseline_tick
                .is_some_and(|baseline| now_tick.saturating_sub(baseline) >= self.every_ticks)
    }

    /// Resets the counters and baseline after a snapshot is taken.
    ///
    /// The next `record_append` sets a fresh baseline, so `now_tick` is accepted for
    /// call-site symmetry but does not itself arm the tick dimension.
    pub fn mark_snapshot(&mut self, now_tick: u64) {
        let _ = now_tick;
        self.pending_events = 0;
        self.pending_bytes = 0;
        self.baseline_tick = None;
    }

    /// Returns events accumulated since the last snapshot.
    #[must_use]
    pub fn pending_events(&self) -> u64 {
        self.pending_events
    }

    /// Returns bytes accumulated since the last snapshot.
    #[must_use]
    pub fn pending_bytes(&self) -> u64 {
        self.pending_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_zero_thresholds_are_rejected() {
        assert_eq!(SnapshotTrigger::new(0, 0, 0), Err(NoTriggerEnabled));
        assert_eq!(
            NoTriggerEnabled.to_string(),
            "at least one snapshot trigger dimension must be non-zero"
        );
        assert!(SnapshotTrigger::new(1, 0, 0).is_ok());
        assert!(SnapshotTrigger::new(0, 1, 0).is_ok());
        assert!(SnapshotTrigger::new(0, 0, 1).is_ok());
    }

    #[test]
    fn event_threshold_fires_exactly_at_the_count() {
        let mut trigger = SnapshotTrigger::new(3, 0, 0).expect("valid trigger");
        trigger.record_append(1, 100, 0);
        trigger.record_append(1, 100, 0);
        assert!(!trigger.should_snapshot(0));
        trigger.record_append(1, 100, 0);
        assert!(trigger.should_snapshot(0));
        assert_eq!(trigger.pending_events(), 3);
    }

    #[test]
    fn byte_threshold_fires_while_event_threshold_is_disabled() {
        let mut trigger = SnapshotTrigger::new(0, 100, 0).expect("valid trigger");
        trigger.record_append(50, 60, 0);
        assert!(!trigger.should_snapshot(0));
        trigger.record_append(50, 40, 0);
        assert!(trigger.should_snapshot(0));
        assert_eq!(trigger.pending_bytes(), 100);
    }

    #[test]
    fn tick_dimension_needs_an_append_and_measures_from_its_baseline() {
        let mut trigger = SnapshotTrigger::new(0, 0, 10).expect("valid trigger");
        assert!(!trigger.should_snapshot(1_000));
        trigger.record_append(1, 1, 100);
        assert!(!trigger.should_snapshot(109));
        assert!(trigger.should_snapshot(110));
        assert!(!trigger.should_snapshot(50));
    }

    #[test]
    fn mark_snapshot_resets_counters_and_baseline() {
        let mut trigger = SnapshotTrigger::new(2, 0, 5).expect("valid trigger");
        trigger.record_append(2, 9, 10);
        assert!(trigger.should_snapshot(10));
        trigger.mark_snapshot(10);
        assert_eq!(trigger.pending_events(), 0);
        assert_eq!(trigger.pending_bytes(), 0);
        assert!(!trigger.should_snapshot(1_000));
        trigger.record_append(1, 1, 20);
        assert!(!trigger.should_snapshot(24));
        assert!(trigger.should_snapshot(25));
    }

    #[test]
    fn counters_saturate_instead_of_overflowing() {
        let mut trigger = SnapshotTrigger::new(u64::MAX, u64::MAX, 0).expect("valid trigger");
        trigger.record_append(u64::MAX, u64::MAX, 0);
        trigger.record_append(u64::MAX, u64::MAX, 0);
        assert_eq!(trigger.pending_events(), u64::MAX);
        assert_eq!(trigger.pending_bytes(), u64::MAX);
        assert!(trigger.should_snapshot(0));
    }
}
