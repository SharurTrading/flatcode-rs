//! A projection that keeps its own position and snapshots its state on a trigger.

pub use crate::event_store::{EventStore, ExpectedVersion};
pub use crate::snapshot_trigger::SnapshotTrigger;
use std::hash::Hash;

/// The outcome of one [`SnapshottingProjection::run`] call.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SnapshottingRunReport {
    /// Number of events applied during the run.
    pub applied: usize,
    /// Last applied global position after the run; zero means none applied yet.
    pub position: u64,
    /// Whether this run stored a fresh snapshot of the state.
    pub snapshot_taken: bool,
}

/// Projection state plus the global position it has reached and its last snapshot.
///
/// Unlike the projection runner, which leaves state and snapshotting to its
/// caller, this type owns the state, tracks the position itself by reading
/// the store's global order directly, and clones the state into an in-memory
/// snapshot whenever its [`SnapshotTrigger`] fires at the end of a run that
/// applied at least one event. Persisting that snapshot (and the position
/// beside it) is the caller's job; [`SnapshottingProjection::from_snapshot`]
/// rebuilds a projection that resumes after the snapshot's position instead
/// of replaying the whole history. Byte thresholds on the trigger never
/// fire here, because every event is recorded as one event of zero bytes.
///
/// ```
/// use app_components::snapshotting_projection::{EventStore, ExpectedVersion, SnapshottingProjection, SnapshotTrigger};
/// let mut store = EventStore::new();
/// store.append("orders", ExpectedVersion::Any, vec!["placed"])?;
/// let trigger = SnapshotTrigger::new(1, 0, 0)?;
/// let mut projection = SnapshottingProjection::new(0_u64, trigger);
/// let report = projection.run(&store, 10, 0, &mut |count, _event| {
///     *count = count.saturating_add(1);
/// });
/// assert_eq!(report.applied, 1);
/// assert!(report.snapshot_taken);
/// assert_eq!(projection.state(), &1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Clone, Debug)]
pub struct SnapshottingProjection<S> {
    state: S,
    position: u64,
    trigger: SnapshotTrigger,
    snapshot: Option<(u64, S)>,
}

impl<S: Clone> SnapshottingProjection<S> {
    /// Creates a projection at position zero (nothing applied, no snapshot).
    #[must_use]
    pub fn new(state: S, trigger: SnapshotTrigger) -> Self {
        Self {
            state,
            position: 0,
            trigger,
            snapshot: None,
        }
    }

    /// Creates a projection restored from a snapshot taken at `position`.
    ///
    /// The next run reads global positions after `position`, and the given
    /// state also becomes the latest snapshot, so
    /// [`SnapshottingProjection::restore_from_snapshot`] can return to it.
    #[must_use]
    pub fn from_snapshot(state: S, position: u64, trigger: SnapshotTrigger) -> Self {
        Self {
            snapshot: Some((position, state.clone())),
            state,
            position,
            trigger,
        }
    }

    /// Applies up to `max_events` unapplied events in global append order.
    ///
    /// `evolve` folds each event into the state; the position advances to
    /// each event before the next is applied. After the batch, if the
    /// trigger fires at `now_tick` and at least one event was applied, the
    /// state is cloned as the latest snapshot at the new position and the
    /// trigger resets. A `max_events` of zero applies nothing and never
    /// snapshots.
    pub fn run<Id, E>(
        &mut self,
        store: &EventStore<Id, E>,
        max_events: usize,
        now_tick: u64,
        evolve: &mut impl FnMut(&mut S, &E),
    ) -> SnapshottingRunReport
    where
        Id: Eq + Hash + Clone,
    {
        let batch = store.read_all(self.position.saturating_add(1), max_events);
        let mut applied = 0_usize;
        for (position, _stream, event) in batch {
            evolve(&mut self.state, event);
            self.position = position;
            self.trigger.record_append(1, 0, now_tick);
            applied = applied.saturating_add(1);
        }
        let snapshot_taken = applied > 0 && self.trigger.should_snapshot(now_tick);
        if snapshot_taken {
            self.snapshot = Some((self.position, self.state.clone()));
            self.trigger.mark_snapshot(now_tick);
        }
        SnapshottingRunReport {
            applied,
            position: self.position,
            snapshot_taken,
        }
    }

    /// Returns the current projection state.
    #[must_use]
    pub const fn state(&self) -> &S {
        &self.state
    }

    /// Returns the last applied global position; zero means none applied yet.
    #[must_use]
    pub const fn position(&self) -> u64 {
        self.position
    }

    /// Returns the snapshot trigger tracking this projection.
    #[must_use]
    pub const fn trigger(&self) -> SnapshotTrigger {
        self.trigger
    }

    /// Returns the latest snapshot as its position and a borrow of its state.
    #[must_use]
    pub fn latest_snapshot(&self) -> Option<(u64, &S)> {
        self.snapshot
            .as_ref()
            .map(|(position, state)| (*position, state))
    }

    /// Resets state and position to the latest snapshot, returning whether one existed.
    ///
    /// The snapshot is kept, the trigger's counters reset (nothing is pending
    /// beyond the snapshot any more), and the next run reapplies the events
    /// after the snapshot's position.
    pub fn restore_from_snapshot(&mut self) -> bool {
        let Some((position, state)) = &self.snapshot else {
            return false;
        };
        self.state = state.clone();
        self.position = *position;
        self.trigger.mark_snapshot(0);
        true
    }

    /// Consumes the projection and returns its latest snapshot, if any.
    #[must_use]
    pub fn into_snapshot(self) -> Option<(u64, S)> {
        self.snapshot
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::event_store::ExpectedVersion;

    #[test]
    fn runs_apply_events_in_global_order_across_calls() {
        let mut store = store_with(&[1, 2]);
        let mut projection = SnapshottingProjection::new(0_i64, trigger(100));
        let first = sum_run(&mut projection, &store, 10);
        assert_eq!(
            first,
            SnapshottingRunReport {
                applied: 2,
                position: 2,
                snapshot_taken: false
            }
        );
        assert_eq!(projection.state(), &3);
        store
            .append("s", ExpectedVersion::Any, vec![4])
            .expect("append later event");
        let second = sum_run(&mut projection, &store, 10);
        assert_eq!(second.applied, 1);
        assert_eq!(second.position, 3);
        assert_eq!(projection.state(), &7);
        assert_eq!(projection.position(), 3);
    }

    #[test]
    fn snapshot_is_taken_at_the_threshold_and_the_trigger_resets() {
        let store = store_with(&[1, 2, 3, 4, 5]);
        let mut projection = SnapshottingProjection::new(0_i64, trigger(3));
        let first = sum_run(&mut projection, &store, 2);
        assert!(!first.snapshot_taken);
        assert_eq!(projection.latest_snapshot(), None);
        let second = sum_run(&mut projection, &store, 2);
        assert!(second.snapshot_taken);
        assert_eq!(projection.latest_snapshot(), Some((4, &10)));
        assert_eq!(projection.trigger().pending_events(), 0);
        let third = sum_run(&mut projection, &store, 2);
        assert_eq!(third.applied, 1);
        assert!(!third.snapshot_taken);
        assert_eq!(projection.latest_snapshot(), Some((4, &10)));
    }

    #[test]
    fn empty_store_and_zero_max_apply_nothing_and_never_snapshot() {
        let mut projection = SnapshottingProjection::new(0_i64, trigger(1));
        let empty = store_with(&[]);
        let report = sum_run(&mut projection, &empty, 10);
        assert_eq!(
            report,
            SnapshottingRunReport {
                applied: 0,
                position: 0,
                snapshot_taken: false
            }
        );
        let store = store_with(&[7]);
        let report = sum_run(&mut projection, &store, 0);
        assert_eq!(report.applied, 0);
        assert!(!report.snapshot_taken);
        assert_eq!(projection.state(), &0);
    }

    #[test]
    fn restore_rewinds_state_and_position_so_a_rerun_reapplies_the_tail() {
        let store = store_with(&[1, 2, 3]);
        let mut projection = SnapshottingProjection::new(0_i64, trigger(2));
        sum_run(&mut projection, &store, 2);
        assert_eq!(projection.latest_snapshot(), Some((2, &3)));
        sum_run(&mut projection, &store, 10);
        assert_eq!(projection.state(), &6);
        assert!(projection.restore_from_snapshot());
        assert_eq!(projection.state(), &3);
        assert_eq!(projection.position(), 2);
        let rerun = sum_run(&mut projection, &store, 10);
        assert_eq!(rerun.applied, 1);
        assert_eq!(projection.state(), &6);
    }

    #[test]
    fn restore_without_a_snapshot_reports_false_and_changes_nothing() {
        let store = store_with(&[5]);
        let mut projection = SnapshottingProjection::new(0_i64, trigger(100));
        sum_run(&mut projection, &store, 10);
        assert!(!projection.restore_from_snapshot());
        assert_eq!(projection.state(), &5);
        assert_eq!(projection.position(), 1);
        assert_eq!(projection.into_snapshot(), None);
    }

    #[test]
    fn from_snapshot_resumes_after_its_position_and_round_trips_out() {
        let store = store_with(&[1, 2, 3, 4]);
        let mut original = SnapshottingProjection::new(0_i64, trigger(2));
        sum_run(&mut original, &store, 2);
        let (position, state) = original.into_snapshot().expect("snapshot at threshold");
        assert_eq!((position, state), (2, 3));
        let mut restored = SnapshottingProjection::from_snapshot(state, position, trigger(2));
        assert_eq!(restored.latest_snapshot(), Some((2, &3)));
        let report = sum_run(&mut restored, &store, 10);
        assert_eq!(report.applied, 2);
        assert_eq!(report.position, 4);
        assert!(report.snapshot_taken);
        assert_eq!(restored.state(), &10);
        assert_eq!(restored.into_snapshot(), Some((4, 10)));
    }

    fn sum_run(
        projection: &mut SnapshottingProjection<i64>,
        store: &EventStore<&'static str, i64>,
        max_events: usize,
    ) -> SnapshottingRunReport {
        projection.run(store, max_events, 0, &mut |state, event| {
            *state = state.saturating_add(*event);
        })
    }

    fn store_with(events: &[i64]) -> EventStore<&'static str, i64> {
        let mut store = EventStore::new();
        if !events.is_empty() {
            store
                .append("s", ExpectedVersion::Any, events.to_vec())
                .expect("append events");
        }
        store
    }

    fn trigger(every_events: u64) -> SnapshotTrigger {
        SnapshotTrigger::new(every_events, 0, 0).expect("valid trigger")
    }
}
