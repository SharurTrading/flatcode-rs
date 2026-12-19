//! Pinned and following inspector identity.
use std::collections::BTreeSet;
/// Inspection target independently of changing live selection.
#[derive(Default, Debug)]
pub struct PinnedInspection {
    live: Option<u64>,
    pinned: Option<u64>,
}
impl PinnedInspection {
    /// Updates the live selection without replacing a pinned target.
    pub const fn follow(&mut self, id: Option<u64>) {
        self.live = id;
    }
    /// Pins the current inspection target if present.
    pub const fn pin(&mut self) -> bool {
        self.pinned = self.current();
        self.pinned.is_some()
    }
    /// Returns to following live selection.
    pub const fn unpin(&mut self) {
        self.pinned = None;
    }
    /// Removes deleted targets from both selections.
    pub fn reconcile(&mut self, valid: &BTreeSet<u64>) {
        self.live = self.live.filter(|id| valid.contains(id));
        self.pinned = self.pinned.filter(|id| valid.contains(id));
    }
    /// Returns the pinned or current live identity.
    #[must_use]
    pub const fn current(&self) -> Option<u64> {
        if self.pinned.is_some() {
            self.pinned
        } else {
            self.live
        }
    }
    /// Whether the inspection is pinned.
    #[must_use]
    pub const fn is_pinned(&self) -> bool {
        self.pinned.is_some()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pin_survives_selection_change_and_unpin_returns_to_live_target() {
        let mut state = PinnedInspection::default();
        assert!(!state.pin());
        state.follow(Some(1));
        assert!(state.pin());
        state.follow(Some(2));
        assert_eq!(state.current(), Some(1));
        state.unpin();
        assert_eq!(state.current(), Some(2));
    }
    #[test]
    fn deleted_pin_reconciles_to_valid_live_target() {
        let mut state = PinnedInspection::default();
        state.follow(Some(1));
        state.pin();
        state.follow(Some(2));
        state.reconcile(&BTreeSet::from([2]));
        assert!(!state.is_pinned());
        assert_eq!(state.current(), Some(2));
    }
}
