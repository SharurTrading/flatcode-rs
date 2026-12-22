//! Load and save event-sourced aggregates against an event store, with snapshots.

pub use crate::event_sourced_aggregate::EventSourcedAggregate;
use crate::event_store::{AppendError, EventStore, ExpectedVersion};
pub use crate::snapshot_trigger::SnapshotTrigger;
use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::hash::Hash;

/// A save rejected because the stream moved since the aggregate was loaded.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SaveError {
    /// Another writer appended to the stream after this load.
    Conflict {
        /// The stream version the save expected (the loaded version).
        expected: u64,
        /// The stream version found in the store.
        actual: u64,
    },
}

impl fmt::Display for SaveError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Conflict { expected, actual } => write!(
                formatter,
                "stream is at version {actual}, not the loaded version {expected}"
            ),
        }
    }
}

impl Error for SaveError {}

/// An aggregate loaded by a repository, carrying its true stream version.
///
/// When a load starts from a snapshot, the wrapped aggregate is seeded with
/// the snapshot state and folds only the tail after it, so the aggregate's
/// own `loaded_version` counts just that tail. This wrapper records the full
/// stream version the state corresponds to, and
/// [`AggregateRepository::save`] writes against that version; treat
/// [`LoadedAggregate::loaded_version`] as authoritative and the wrapped
/// aggregate's version counters as snapshot-relative.
#[derive(Debug)]
pub struct LoadedAggregate<S, E> {
    aggregate: EventSourcedAggregate<S, E>,
    loaded_version: u64,
}

impl<S, E> LoadedAggregate<S, E> {
    /// Borrows the wrapped aggregate.
    #[must_use]
    pub const fn aggregate(&self) -> &EventSourcedAggregate<S, E> {
        &self.aggregate
    }

    /// Mutably borrows the wrapped aggregate, for example to execute commands.
    #[must_use]
    pub const fn aggregate_mut(&mut self) -> &mut EventSourcedAggregate<S, E> {
        &mut self.aggregate
    }

    /// Returns the stream version this state was loaded at (or last saved to).
    #[must_use]
    pub const fn loaded_version(&self) -> u64 {
        self.loaded_version
    }

    /// Borrows the aggregate's current folded state.
    #[must_use]
    pub const fn state(&self) -> &S {
        self.aggregate.state()
    }
}

/// An in-memory repository of event-sourced aggregates over one [`EventStore`].
///
/// Loading starts from the newest in-memory snapshot for the stream when one
/// exists and replays only the events after it; otherwise it folds the whole
/// stream over the caller's initial state. Saving appends the aggregate's
/// pending events under an exact-version check against the version recorded
/// in the [`LoadedAggregate`], so a stream written by anyone else since the
/// load fails with [`SaveError::Conflict`] and the pending events are put
/// back untouched for a reload-and-retry.
///
/// Snapshots are per stream: each stream accumulates appended events on its
/// own [`SnapshotTrigger`] built from the `every_events` threshold, and when
/// it fires after a save, the just-saved state is cloned as that stream's
/// snapshot. Snapshots live only in this repository's memory. A threshold of
/// zero disables snapshots entirely.
#[derive(Debug)]
pub struct AggregateRepository<Id, S, E> {
    store: EventStore<Id, E>,
    snapshots: HashMap<Id, (u64, S)>,
    triggers: HashMap<Id, SnapshotTrigger>,
    snapshot_template: Option<SnapshotTrigger>,
    every_events: u64,
}

impl<Id, S, E> Default for AggregateRepository<Id, S, E> {
    fn default() -> Self {
        Self {
            store: EventStore::default(),
            snapshots: HashMap::new(),
            triggers: HashMap::new(),
            snapshot_template: None,
            every_events: 0,
        }
    }
}

impl<Id: Eq + Hash + Clone, S: Clone, E: Clone> AggregateRepository<Id, S, E> {
    /// Creates an empty repository snapshotting every `every_events` saved
    /// events per stream; zero disables snapshots.
    #[must_use]
    pub fn new(every_events: u64) -> Self {
        Self {
            snapshot_template: if every_events == 0 {
                None
            } else {
                SnapshotTrigger::new(every_events, 0, 0).ok()
            },
            every_events,
            ..Self::default()
        }
    }

    /// Loads the aggregate for `id`, folding from its snapshot when present.
    ///
    /// Without a snapshot the fold starts at `initial`; `initial` is unused
    /// when a snapshot seeds the state. An absent stream loads as `initial`
    /// at version zero.
    #[must_use]
    pub fn load(
        &self,
        id: &Id,
        initial: S,
        evolve: &mut impl FnMut(&mut S, &E),
    ) -> LoadedAggregate<S, E> {
        let (base_state, base_version) = match self.snapshots.get(id) {
            Some((version, state)) => (state.clone(), *version),
            None => (initial, 0),
        };
        let tail: Vec<E> = self
            .store
            .read_stream(id, base_version.saturating_add(1), usize::MAX)
            .into_iter()
            .cloned()
            .collect();
        let mut aggregate = EventSourcedAggregate::new(base_state);
        aggregate.apply_history(tail, evolve);
        LoadedAggregate {
            aggregate,
            loaded_version: self.store.stream_version(id),
        }
    }

    /// Appends `loaded`'s pending events to `id`'s stream.
    ///
    /// With no pending events this is a no-op returning the loaded version.
    /// On success the aggregate's save is confirmed, the returned version is
    /// the new stream version, and `loaded` can keep executing and saving
    /// against it; a snapshot is stored when the stream's trigger fires.
    ///
    /// # Errors
    ///
    /// Returns [`SaveError::Conflict`] when the stream is no longer at the
    /// loaded version; the pending events are restored to the aggregate in
    /// order and its state and loaded version are unchanged.
    pub fn save(&mut self, id: &Id, loaded: &mut LoadedAggregate<S, E>) -> Result<u64, SaveError> {
        let events = loaded.aggregate.take_pending();
        if events.is_empty() {
            // take_pending recorded zero in-flight events; confirm is a no-op
            // but keeps the aggregate's save protocol balanced.
            loaded.aggregate.confirm_saved();
            return Ok(loaded.loaded_version);
        }
        let appended = u64::try_from(events.len()).unwrap_or(u64::MAX);
        let expected = loaded.loaded_version;
        match self
            .store
            .append(id.clone(), ExpectedVersion::Exact(expected), events)
        {
            Ok(new_version) => {
                loaded.aggregate.confirm_saved();
                loaded.loaded_version = new_version;
                self.maybe_snapshot(id, appended, new_version, loaded);
                Ok(new_version)
            }
            Err(AppendError::WrongVersion { actual, events, .. }) => {
                loaded.aggregate.restore_pending(events);
                Err(SaveError::Conflict { expected, actual })
            }
            Err(AppendError::EmptyBatch { events }) => {
                // Unreachable through the empty check above; restore anyway so
                // no event is ever dropped.
                loaded.aggregate.restore_pending(events);
                Err(SaveError::Conflict {
                    expected,
                    actual: self.store.stream_version(id),
                })
            }
        }
    }

    /// Records one successful append on the stream's trigger and snapshots when due.
    fn maybe_snapshot(
        &mut self,
        id: &Id,
        appended: u64,
        new_version: u64,
        loaded: &LoadedAggregate<S, E>,
    ) {
        let Some(template) = self.snapshot_template else {
            return;
        };
        let due = {
            let trigger = self.triggers.entry(id.clone()).or_insert(template);
            trigger.record_append(appended, 0, 0);
            trigger.should_snapshot(0)
        };
        if due {
            self.snapshots
                .insert(id.clone(), (new_version, loaded.state().clone()));
            if let Some(trigger) = self.triggers.get_mut(id) {
                trigger.mark_snapshot(0);
            }
        }
    }

    /// Returns the underlying event store.
    #[must_use]
    pub const fn store(&self) -> &EventStore<Id, E> {
        &self.store
    }

    /// Returns a stream's current version, or zero when it does not exist.
    #[must_use]
    pub fn stream_version(&self, id: &Id) -> u64 {
        self.store.stream_version(id)
    }

    /// Returns the stored snapshot for `id` as its version and state, if any.
    #[must_use]
    pub fn snapshot(&self, id: &Id) -> Option<(u64, &S)> {
        self.snapshots
            .get(id)
            .map(|(version, state)| (*version, state))
    }

    /// Returns the per-stream snapshot threshold; zero means disabled.
    #[must_use]
    pub const fn snapshot_every_events(&self) -> u64 {
        self.every_events
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn load_absent_stream_then_save_and_reload_folds_history() {
        let mut repository = AggregateRepository::new(0);
        let mut loaded = load_counter(&repository, "counter-1");
        assert_eq!(loaded.loaded_version(), 0);
        assert_eq!(loaded.state(), &100);
        execute_add(&mut loaded, &[1, 2]);
        assert_eq!(repository.save(&"counter-1", &mut loaded), Ok(2));
        assert_eq!(loaded.loaded_version(), 2);
        assert_eq!(repository.stream_version(&"counter-1"), 2);
        let reloaded = load_counter(&repository, "counter-1");
        assert_eq!(reloaded.state(), &103);
        assert_eq!(reloaded.loaded_version(), 2);
        assert_eq!(reloaded.aggregate().loaded_version(), 2);
        assert_eq!(repository.snapshot_every_events(), 0);
        assert_eq!(repository.snapshot(&"counter-1"), None);
    }

    #[test]
    fn save_without_pending_events_is_a_noop_returning_loaded_version() {
        let mut repository: AggregateRepository<&str, u64, u64> = AggregateRepository::default();
        let mut loaded = load_counter(&repository, "idle");
        assert_eq!(repository.save(&"idle", &mut loaded), Ok(0));
        execute_add(&mut loaded, &[5]);
        assert_eq!(repository.save(&"idle", &mut loaded), Ok(1));
        assert_eq!(repository.save(&"idle", &mut loaded), Ok(1));
        assert_eq!(repository.store().total_events(), 1);
        assert_eq!(loaded.state(), &105);
    }

    #[test]
    fn stale_save_conflicts_and_pending_events_are_restored() {
        let mut repository = AggregateRepository::new(0);
        let mut first = load_counter(&repository, "shared");
        let mut second = load_counter(&repository, "shared");
        execute_add(&mut first, &[1]);
        execute_add(&mut second, &[10, 20]);
        assert_eq!(repository.save(&"shared", &mut first), Ok(1));
        assert_eq!(
            repository.save(&"shared", &mut second),
            Err(SaveError::Conflict {
                expected: 0,
                actual: 1
            })
        );
        assert_eq!(second.loaded_version(), 0);
        assert_eq!(second.state(), &130);
        assert_eq!(second.aggregate().pending_count(), 2);
        assert_eq!(
            SaveError::Conflict {
                expected: 0,
                actual: 1
            }
            .to_string(),
            "stream is at version 1, not the loaded version 0"
        );
        let mut reloaded = load_counter(&repository, "shared");
        assert_eq!(reloaded.state(), &101);
        execute_add(&mut reloaded, &[10, 20]);
        assert_eq!(repository.save(&"shared", &mut reloaded), Ok(3));
    }

    #[test]
    fn snapshot_at_the_threshold_seeds_loads_with_only_a_tail_replay() {
        let mut repository = AggregateRepository::new(2);
        let mut loaded = load_counter(&repository, "snapped");
        execute_add(&mut loaded, &[1, 2]);
        assert_eq!(repository.save(&"snapped", &mut loaded), Ok(2));
        assert_eq!(repository.snapshot(&"snapped"), Some((2, &103)));
        execute_add(&mut loaded, &[4]);
        assert_eq!(repository.save(&"snapped", &mut loaded), Ok(3));
        assert_eq!(repository.snapshot(&"snapped"), Some((2, &103)));

        let mut from_snapshot = repository.load(&"snapped", 0, &mut |state, add| {
            *state = state.saturating_add(*add);
        });
        assert_eq!(from_snapshot.state(), &107);
        assert_eq!(from_snapshot.loaded_version(), 3);
        // The wrapped aggregate only folded the one tail event.
        assert_eq!(from_snapshot.aggregate().loaded_version(), 1);
        execute_add(&mut from_snapshot, &[8]);
        assert_eq!(repository.save(&"snapped", &mut from_snapshot), Ok(4));
        assert_eq!(repository.snapshot(&"snapped"), Some((4, &115)));
    }

    #[test]
    fn streams_track_versions_and_snapshot_triggers_independently() {
        let mut repository = AggregateRepository::new(2);
        let mut one = load_counter(&repository, "one");
        let mut two = load_counter(&repository, "two");
        execute_add(&mut one, &[1]);
        execute_add(&mut two, &[2]);
        assert_eq!(repository.save(&"one", &mut one), Ok(1));
        assert_eq!(repository.save(&"two", &mut two), Ok(1));
        assert_eq!(repository.snapshot(&"one"), None);
        assert_eq!(repository.snapshot(&"two"), None);
        execute_add(&mut one, &[1]);
        assert_eq!(repository.save(&"one", &mut one), Ok(2));
        assert_eq!(repository.snapshot(&"one"), Some((2, &102)));
        assert_eq!(repository.snapshot(&"two"), None);
        assert_eq!(load_counter(&repository, "two").state(), &102);
    }

    #[test]
    fn decisions_that_fail_leave_nothing_pending_to_save() {
        let mut repository = AggregateRepository::new(0);
        let mut loaded = load_counter(&repository, "guarded");
        let result = loaded.aggregate_mut().execute(
            (),
            |_, ()| Err::<Vec<u64>, _>("rejected"),
            &mut |state, add| *state = state.saturating_add(*add),
        );
        assert_eq!(result, Err("rejected"));
        assert_eq!(loaded.state(), &100);
        assert_eq!(repository.save(&"guarded", &mut loaded), Ok(0));
        assert_eq!(repository.store().total_events(), 0);
    }

    fn load_counter(
        repository: &AggregateRepository<&'static str, u64, u64>,
        id: &'static str,
    ) -> LoadedAggregate<u64, u64> {
        repository.load(&id, 100, &mut |state, add| {
            *state = state.saturating_add(*add);
        })
    }

    fn execute_add(loaded: &mut LoadedAggregate<u64, u64>, events: &[u64]) {
        let produced = loaded
            .aggregate_mut()
            .execute(
                events.to_vec(),
                |_, decided| Ok::<_, ()>(decided),
                &mut |state, add| *state = state.saturating_add(*add),
            )
            .expect("decision succeeds");
        assert_eq!(produced, events.len());
    }
}
