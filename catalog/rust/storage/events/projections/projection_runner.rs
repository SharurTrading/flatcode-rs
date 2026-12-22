//! Apply event-store events to a projection in bounded runs, with snapshot timing.

pub use crate::event_store::{EventStore, ExpectedVersion};
pub use crate::snapshot_trigger::SnapshotTrigger;
use std::hash::Hash;

/// The outcome of one [`ProjectionRunner::run_available`] call.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct RunReport {
    /// Number of events applied during the run.
    pub applied: usize,
    /// Last applied global position after the run; zero means none applied yet.
    pub position: u64,
    /// Whether the snapshot trigger fired at the run's tick.
    pub snapshot_due: bool,
}

/// Drives a projection from an [`EventStore`], remembering how far it has caught up.
///
/// The runner's position is the last applied global position (zero before any run).
/// `EventStore::read_all` takes a 1-based start position where zero also means the
/// start, so each run reads from `position + 1`: from 1 on the first run, and from
/// the next unapplied event after that. The position returned in [`RunReport`] is
/// the value a caller checkpoints alongside its projection state.
///
/// Every applied event is recorded on the [`SnapshotTrigger`] as one event of zero
/// bytes at the run's tick, so byte thresholds never fire from this runner. When
/// the report says a snapshot is due, the caller snapshots its projection and then
/// calls [`ProjectionRunner::mark_snapshot`].
///
/// ```
/// use app_components::projection_runner::{EventStore, ExpectedVersion, ProjectionRunner, SnapshotTrigger};
/// let mut store = EventStore::new();
/// store.append("orders", ExpectedVersion::Any, vec!["placed"])?;
/// let mut runner = ProjectionRunner::new(SnapshotTrigger::new(10, 0, 0)?);
/// let mut seen = Vec::new();
/// let report = runner.run_available(&store, 10, 0, &mut |_, _, event| seen.push(*event));
/// assert_eq!(report.applied, 1);
/// assert_eq!(seen, ["placed"]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ProjectionRunner {
    position: u64,
    trigger: SnapshotTrigger,
}

impl ProjectionRunner {
    /// Creates a runner at position zero (nothing applied) with `trigger`.
    #[must_use]
    pub const fn new(trigger: SnapshotTrigger) -> Self {
        Self {
            position: 0,
            trigger,
        }
    }

    /// Applies up to `max_events` unapplied events in global order.
    ///
    /// `apply` receives each event's global position, stream and event; after an
    /// event is applied the position advances to it before the next is applied. A
    /// `max_events` of zero applies nothing but still reports snapshot state.
    pub fn run_available<S, E>(
        &mut self,
        store: &EventStore<S, E>,
        max_events: usize,
        now_tick: u64,
        apply: &mut impl FnMut(u64, &S, &E),
    ) -> RunReport
    where
        S: Eq + Hash + Clone,
    {
        let batch = store.read_all(self.position.saturating_add(1), max_events);
        let mut applied = 0_usize;
        for (position, stream, event) in batch {
            apply(position, stream, event);
            self.position = position;
            self.trigger.record_append(1, 0, now_tick);
            applied = applied.saturating_add(1);
        }
        RunReport {
            applied,
            position: self.position,
            snapshot_due: self.trigger.should_snapshot(now_tick),
        }
    }

    /// Resets the snapshot trigger after the caller has taken a snapshot.
    pub fn mark_snapshot(&mut self, now_tick: u64) {
        self.trigger.mark_snapshot(now_tick);
    }

    /// Returns the last applied global position; zero means none applied yet.
    #[must_use]
    pub const fn position(&self) -> u64 {
        self.position
    }

    /// Returns the snapshot trigger tracking this runner.
    #[must_use]
    pub const fn trigger(&self) -> SnapshotTrigger {
        self.trigger
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_store::ExpectedVersion;

    #[test]
    fn first_run_applies_from_the_first_global_position() {
        let store = store_with(&["a", "b"]);
        let mut runner = runner(10);
        let mut seen: Vec<(u64, &str, &str)> = Vec::new();
        let report = runner.run_available(&store, 10, 0, &mut |position, stream, event| {
            seen.push((position, stream, event));
        });
        assert_eq!(seen, [(1, "s", "a"), (2, "s", "b")]);
        assert_eq!(
            report,
            RunReport {
                applied: 2,
                position: 2,
                snapshot_due: false
            }
        );
        assert_eq!(runner.position(), 2);
    }

    #[test]
    fn later_runs_resume_after_the_last_applied_event() {
        let mut store = store_with(&["a"]);
        let mut runner = runner(10);
        let mut seen: Vec<&str> = Vec::new();
        runner.run_available(&store, 10, 0, &mut |_, _, event| seen.push(*event));
        store
            .append("s", ExpectedVersion::Any, vec!["b", "c"])
            .expect("append more events");
        let report = runner.run_available(&store, 10, 0, &mut |_, _, event| seen.push(*event));
        assert_eq!(seen, ["a", "b", "c"]);
        assert_eq!(report.applied, 2);
        assert_eq!(report.position, 3);
    }

    #[test]
    fn max_events_bounds_one_run() {
        let store = store_with(&["a", "b", "c"]);
        let mut runner = runner(10);
        let mut seen: Vec<&str> = Vec::new();
        let first = runner.run_available(&store, 2, 0, &mut |_, _, event| seen.push(*event));
        assert_eq!(first.applied, 2);
        assert_eq!(first.position, 2);
        let second = runner.run_available(&store, 2, 0, &mut |_, _, event| seen.push(*event));
        assert_eq!(second.applied, 1);
        assert_eq!(seen, ["a", "b", "c"]);
    }

    #[test]
    fn empty_store_and_zero_max_apply_nothing() {
        let mut runner = runner(10);
        let empty = store_with(&[]);
        let report = runner.run_available(&empty, 10, 0, &mut |_, _, _| ());
        assert_eq!(
            report,
            RunReport {
                applied: 0,
                position: 0,
                snapshot_due: false
            }
        );
        let store = store_with(&["a"]);
        let report = runner.run_available(&store, 0, 0, &mut |_, _, _| ());
        assert_eq!(report.applied, 0);
        assert_eq!(runner.position(), 0);
    }

    #[test]
    fn snapshot_is_due_at_the_event_threshold_until_marked() {
        let store = store_with(&["a", "b", "c"]);
        let mut runner = runner(3);
        let report = runner.run_available(&store, 2, 5, &mut |_, _, _| ());
        assert!(!report.snapshot_due);
        let report = runner.run_available(&store, 2, 5, &mut |_, _, _| ());
        assert!(report.snapshot_due);
        assert_eq!(runner.trigger().pending_events(), 3);
        runner.mark_snapshot(5);
        let report = runner.run_available(&store, 2, 5, &mut |_, _, _| ());
        assert_eq!(report.applied, 0);
        assert!(!report.snapshot_due);
        assert_eq!(runner.trigger().pending_events(), 0);
    }

    #[test]
    fn global_order_spans_streams_in_append_order() {
        let mut store = EventStore::new();
        store
            .append("one", ExpectedVersion::Any, vec!["a"])
            .expect("append to first stream");
        store
            .append("two", ExpectedVersion::Any, vec!["b"])
            .expect("append to second stream");
        store
            .append("one", ExpectedVersion::Any, vec!["c"])
            .expect("append to first stream again");
        let mut runner = runner(10);
        let mut seen: Vec<(u64, &str, &str)> = Vec::new();
        runner.run_available(&store, 10, 0, &mut |position, stream, event| {
            seen.push((position, stream, event));
        });
        assert_eq!(seen, [(1, "one", "a"), (2, "two", "b"), (3, "one", "c")]);
    }

    fn store_with(events: &[&'static str]) -> EventStore<&'static str, &'static str> {
        let mut store = EventStore::new();
        if !events.is_empty() {
            store
                .append("s", ExpectedVersion::Any, events.to_vec())
                .expect("append events");
        }
        store
    }

    fn runner(every_events: u64) -> ProjectionRunner {
        let trigger = SnapshotTrigger::new(every_events, 0, 0).expect("valid trigger");
        ProjectionRunner::new(trigger)
    }
}
