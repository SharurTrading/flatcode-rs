//! Event-sourced aggregate with explicit pending-event save protocol.

use std::mem;

/// One aggregate whose state folds from events and whose new events wait
/// to be saved before they count toward its persisted version.
///
/// The save protocol is three steps. First [`take_pending`] hands the
/// pending events to the caller and remembers how many were taken as
/// in flight. On a successful save the caller resumes with
/// [`confirm_saved`], which advances the persisted version by that count.
/// On a failed save the caller hands the events back through
/// [`restore_pending`], which puts them in front of any events produced
/// meanwhile and clears the in-flight count, so nothing is lost or
/// double-counted. `version` always means the persisted version; pending
/// and in-flight events count only in [`pending_version`].
///
/// [`take_pending`]: EventSourcedAggregate::take_pending
/// [`confirm_saved`]: EventSourcedAggregate::confirm_saved
/// [`restore_pending`]: EventSourcedAggregate::restore_pending
/// [`pending_version`]: EventSourcedAggregate::pending_version
///
/// ```
/// use app_components::event_sourced_aggregate::EventSourcedAggregate;
/// let mut counter = EventSourcedAggregate::new(0_u64);
/// counter.apply_history([5_u64], &mut |state, add| *state = state.saturating_add(*add));
/// assert_eq!(counter.loaded_version(), 1);
/// counter
///     .execute(3_u64, |_, add| Ok::<_, ()>(vec![add]), &mut |state, add| {
///         *state = state.saturating_add(*add);
///     }).map_err(|()| "rejected")?;
/// assert_eq!(*counter.state(), 8);
/// assert_eq!(counter.take_pending(), [3]);
/// counter.confirm_saved();
/// assert_eq!(counter.loaded_version(), 2);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct EventSourcedAggregate<S, E> {
    state: S,
    version: u64,
    pending: Vec<E>,
    inflight: usize,
}

impl<S, E> EventSourcedAggregate<S, E> {
    /// Creates an aggregate at persisted version 0 with no pending events.
    #[must_use]
    pub fn new(initial_state: S) -> Self {
        Self {
            state: initial_state,
            version: 0,
            pending: Vec::new(),
            inflight: 0,
        }
    }

    /// Folds persisted history through `evolve`, advancing the version by
    /// the number of events applied. History never becomes pending.
    pub fn apply_history(
        &mut self,
        events: impl IntoIterator<Item = E>,
        evolve: &mut impl FnMut(&mut S, &E),
    ) {
        let mut applied = 0_u64;
        for event in events {
            evolve(&mut self.state, &event);
            applied = applied.saturating_add(1);
        }
        self.version = self.version.saturating_add(applied);
    }

    /// Decides a command against the current state, evolves each produced
    /// event, and queues the events as pending.
    ///
    /// Returns how many events the command produced. The persisted version
    /// does not move until the events are taken and confirmed saved.
    ///
    /// # Errors
    /// Returns the decision error unchanged; state and pending are untouched.
    pub fn execute<C, Err>(
        &mut self,
        command: C,
        decide: impl FnOnce(&S, C) -> Result<Vec<E>, Err>,
        evolve: &mut impl FnMut(&mut S, &E),
    ) -> Result<usize, Err> {
        let events = decide(&self.state, command)?;
        let produced = events.len();
        for event in &events {
            evolve(&mut self.state, event);
        }
        self.pending.extend(events);
        Ok(produced)
    }

    /// Takes the pending events for saving, remembering their count as
    /// in flight until [`confirm_saved`] or [`restore_pending`].
    ///
    /// [`confirm_saved`]: Self::confirm_saved
    /// [`restore_pending`]: Self::restore_pending
    pub fn take_pending(&mut self) -> Vec<E> {
        let taken = mem::take(&mut self.pending);
        self.inflight = self.inflight.saturating_add(taken.len());
        taken
    }

    /// Confirms the in-flight events were saved, advancing the version.
    pub fn confirm_saved(&mut self) {
        self.version = self
            .version
            .saturating_add(u64::try_from(self.inflight).unwrap_or(u64::MAX));
        self.inflight = 0;
    }

    /// Puts events from a failed save back in front of newer pending
    /// events and clears the in-flight count.
    pub fn restore_pending(&mut self, events: Vec<E>) {
        let mut restored = events;
        restored.append(&mut self.pending);
        self.pending = restored;
        self.inflight = 0;
    }

    /// Returns the persisted version: history plus confirmed saves.
    #[must_use]
    pub const fn loaded_version(&self) -> u64 {
        self.version
    }

    /// Returns the version this aggregate will hold once every pending
    /// and in-flight event is saved.
    #[must_use]
    pub fn pending_version(&self) -> u64 {
        let unsaved = self.inflight.saturating_add(self.pending.len());
        self.version
            .saturating_add(u64::try_from(unsaved).unwrap_or(u64::MAX))
    }

    /// Borrows the current folded state.
    #[must_use]
    pub const fn state(&self) -> &S {
        &self.state
    }

    /// Returns how many events wait to be taken for saving.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn history_folds_state_and_advances_loaded_version() {
        let mut counter = aggregate();
        counter.apply_history([1_u64, 2, 3], &mut add);
        assert_eq!(*counter.state(), 6);
        assert_eq!(counter.loaded_version(), 3);
        assert_eq!(counter.pending_version(), 3);
        assert_eq!(counter.pending_count(), 0);
        assert_eq!(counter.take_pending(), [] as [u64; 0]);
    }

    fn aggregate() -> EventSourcedAggregate<u64, u64> {
        EventSourcedAggregate::new(0)
    }

    #[allow(
        clippy::trivially_copy_pass_by_ref,
        reason = "The generic callback accepts a reference to the stored type."
    )]
    fn add(state: &mut u64, event: &u64) {
        *state = state.saturating_add(*event);
    }

    #[test]
    fn execute_evolves_state_and_queues_pending_without_version() {
        let mut counter = aggregate();
        let produced = counter
            .execute(4_u64, |_, n| Ok::<_, ()>(vec![n, n]), &mut add)
            .expect("decision succeeds");
        assert_eq!(produced, 2);
        assert_eq!(*counter.state(), 8);
        assert_eq!(counter.loaded_version(), 0);
        assert_eq!(counter.pending_version(), 2);
        assert_eq!(counter.pending_count(), 2);
    }

    #[test]
    fn failed_decision_leaves_state_and_pending_untouched() {
        let mut counter = aggregate();
        counter.apply_history([5_u64], &mut add);
        let result = counter.execute((), |_, ()| Err::<Vec<u64>, _>("rejected"), &mut add);
        assert_eq!(result, Err("rejected"));
        assert_eq!(*counter.state(), 5);
        assert_eq!(counter.loaded_version(), 1);
        assert_eq!(counter.pending_count(), 0);
    }

    #[test]
    fn take_and_confirm_advance_the_persisted_version_once() {
        let mut counter = aggregate();
        counter
            .execute(2_u64, |_, n| Ok::<_, ()>(vec![n]), &mut add)
            .expect("decision succeeds");
        assert_eq!(counter.take_pending(), [2]);
        assert_eq!(counter.pending_count(), 0);
        assert_eq!(counter.loaded_version(), 0);
        assert_eq!(counter.pending_version(), 1);
        counter.confirm_saved();
        assert_eq!(counter.loaded_version(), 1);
        counter.confirm_saved();
        assert_eq!(counter.loaded_version(), 1);
        assert_eq!(counter.take_pending(), [] as [u64; 0]);
    }

    #[test]
    fn restore_after_failed_save_puts_events_back_in_front() {
        let mut counter = aggregate();
        counter
            .execute(1_u64, |_, n| Ok::<_, ()>(vec![n]), &mut add)
            .expect("decision succeeds");
        let taken = counter.take_pending();
        counter
            .execute(2_u64, |_, n| Ok::<_, ()>(vec![n]), &mut add)
            .expect("decision succeeds");
        counter.restore_pending(taken);
        assert_eq!(counter.loaded_version(), 0);
        assert_eq!(counter.pending_version(), 2);
        assert_eq!(counter.take_pending(), [1, 2]);
        counter.confirm_saved();
        assert_eq!(counter.loaded_version(), 2);
        assert_eq!(*counter.state(), 3);
    }

    #[test]
    fn empty_decision_produces_no_events() {
        let mut counter = aggregate();
        let produced = counter
            .execute((), |_, ()| Ok::<_, ()>(Vec::new()), &mut add)
            .expect("decision succeeds");
        assert_eq!(produced, 0);
        assert_eq!(*counter.state(), 0);
        assert_eq!(counter.pending_version(), 0);
        assert_eq!(counter.take_pending(), [] as [u64; 0]);
        counter.confirm_saved();
        assert_eq!(counter.loaded_version(), 0);
    }
}
