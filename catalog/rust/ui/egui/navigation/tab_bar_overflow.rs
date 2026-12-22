//! Tab strip state model with pinning, MRU fallback, batch close and dirty guard.

/// One open document tab managed by [`TabBarState`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ManagedTab {
    /// Stable unique tab identifier.
    pub id: u64,
    /// Display title.
    pub label: String,
    /// Pinned tabs stay grouped at the start and resist unforced closing.
    pub pinned: bool,
    /// Dirty tabs require confirmation (`force = true`) before closing.
    pub dirty: bool,
}

/// Outcome of attempting to close a single tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseTabOutcome {
    /// Tab was removed; `next_active` reports the new active tab if any.
    Closed {
        /// Identifier of the removed tab.
        id: u64,
        /// Active tab after removal (MRU fallback when closing the active tab).
        next_active: Option<u64>,
    },
    /// Dirty tab requires explicit confirmation before closing.
    NeedsConfirm(u64),
    /// Pinned tab cannot be closed without `force = true`.
    Pinned(u64),
    /// No tab with the requested identifier was open.
    NotFound,
}

/// Summary of a bulk close operation such as close-others or close-right.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BatchCloseResult {
    /// Identifiers removed by the operation.
    pub closed: Vec<u64>,
    /// Unpinned dirty tabs preserved pending user confirmation.
    pub skipped_dirty: Vec<u64>,
}

/// Pure tab strip model supporting pinned grouping, MRU active fallback,
/// close-others, close-right, dirty close guard and visible/overflow splitting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabBarState {
    tabs: Vec<ManagedTab>,
    active: Option<u64>,
    mru: Vec<u64>,
}

impl TabBarState {
    /// Creates an empty tab bar state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            tabs: Vec::new(),
            active: None,
            mru: Vec::new(),
        }
    }

    /// Current ordered tabs (pinned tabs precede unpinned tabs).
    #[must_use]
    pub fn tabs(&self) -> &[ManagedTab] {
        &self.tabs
    }

    /// Currently active tab identifier, if any.
    #[must_use]
    pub const fn active(&self) -> Option<u64> {
        self.active
    }

    /// Number of open tabs.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.tabs.len()
    }

    /// Whether no tabs are currently open.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.tabs.is_empty()
    }

    /// Opens a new tab (or updates and activates an existing tab with the same ID).
    pub fn open(&mut self, tab: ManagedTab) {
        let id = tab.id;
        if let Some(existing) = self.tabs.iter_mut().find(|t| t.id == id) {
            existing.label = tab.label;
            existing.dirty = tab.dirty;
            let _ = self.set_pinned(id, tab.pinned);
        } else if tab.pinned {
            let insert_at = self.tabs.iter().take_while(|t| t.pinned).count();
            self.tabs.insert(insert_at, tab);
        } else {
            self.tabs.push(tab);
        }
        self.record_active(id);
    }

    /// Activates an existing tab and promotes it in the MRU history.
    pub fn activate(&mut self, id: u64) -> bool {
        if !self.tabs.iter().any(|t| t.id == id) {
            return false;
        }
        self.record_active(id);
        true
    }

    /// Pins or unpins a tab while preserving relative order inside each group.
    pub fn set_pinned(&mut self, id: u64, pinned: bool) -> bool {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return false;
        };
        if let Some(entry) = self.tabs.get_mut(pos) {
            entry.pinned = pinned;
        }
        let mut pinned_group = Vec::new();
        let mut unpinned_group = Vec::new();
        for tab in self.tabs.drain(..) {
            if tab.pinned {
                pinned_group.push(tab);
            } else {
                unpinned_group.push(tab);
            }
        }
        pinned_group.extend(unpinned_group);
        self.tabs = pinned_group;
        true
    }

    /// Updates the unsaved/dirty marker for a tab.
    pub fn set_dirty(&mut self, id: u64, dirty: bool) -> bool {
        if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == id) {
            tab.dirty = dirty;
            true
        } else {
            false
        }
    }

    /// Attempts to close `id`. Pinned and dirty tabs are guarded unless `force` is true.
    pub fn close(&mut self, id: u64, force: bool) -> CloseTabOutcome {
        let Some(pos) = self.tabs.iter().position(|t| t.id == id) else {
            return CloseTabOutcome::NotFound;
        };
        let Some(tab) = self.tabs.get(pos) else {
            return CloseTabOutcome::NotFound;
        };
        if tab.pinned && !force {
            return CloseTabOutcome::Pinned(id);
        }
        if tab.dirty && !force {
            return CloseTabOutcome::NeedsConfirm(id);
        }
        self.tabs.remove(pos);
        self.mru.retain(|item| *item != id);
        if self.active == Some(id) {
            self.active = self.pick_fallback(pos);
        }
        CloseTabOutcome::Closed {
            id,
            next_active: self.active,
        }
    }

    /// Closes all unpinned clean tabs except `keep_id`, preserving pinned tabs
    /// and reporting any dirty tabs skipped for confirmation. A missing `keep_id`
    /// leaves the tab state unchanged.
    pub fn close_others(&mut self, keep_id: u64) -> BatchCloseResult {
        let mut result = BatchCloseResult::default();
        if !self.tabs.iter().any(|tab| tab.id == keep_id) {
            return result;
        }
        let candidates: Vec<u64> = self
            .tabs
            .iter()
            .filter(|t| t.id != keep_id && !t.pinned)
            .map(|t| t.id)
            .collect();
        for id in candidates {
            match self.close(id, false) {
                CloseTabOutcome::Closed { .. } => result.closed.push(id),
                CloseTabOutcome::NeedsConfirm(dirty_id) => result.skipped_dirty.push(dirty_id),
                CloseTabOutcome::Pinned(_) | CloseTabOutcome::NotFound => {}
            }
        }
        let _ = self.activate(keep_id);
        result
    }

    /// Closes unpinned clean tabs strictly to the right of `anchor_id`.
    pub fn close_right(&mut self, anchor_id: u64) -> BatchCloseResult {
        let mut result = BatchCloseResult::default();
        let Some(anchor_pos) = self.tabs.iter().position(|t| t.id == anchor_id) else {
            return result;
        };
        let start = anchor_pos.saturating_add(1);
        let candidates: Vec<u64> = self
            .tabs
            .get(start..)
            .unwrap_or(&[])
            .iter()
            .filter(|t| !t.pinned)
            .map(|t| t.id)
            .collect();
        for id in candidates {
            match self.close(id, false) {
                CloseTabOutcome::Closed { .. } => result.closed.push(id),
                CloseTabOutcome::NeedsConfirm(dirty_id) => result.skipped_dirty.push(dirty_id),
                CloseTabOutcome::Pinned(_) | CloseTabOutcome::NotFound => {}
            }
        }
        result
    }

    /// Splits tab IDs into visible and overflow sets up to `max_visible`,
    /// keeping the active tab visible whenever `max_visible > 0`, then filling
    /// the remaining slots in tab order (pinned tabs first).
    #[must_use]
    pub fn split_visible_and_overflow(&self, max_visible: usize) -> (Vec<u64>, Vec<u64>) {
        if max_visible == 0 {
            return (Vec::new(), self.tabs.iter().map(|t| t.id).collect());
        }
        let mut visible: Vec<u64> = self.tabs.iter().map(|tab| tab.id).collect();
        let mut overflow = visible.split_off(max_visible.min(visible.len()));
        if let Some(active_id) = self.active
            && let Some(overflow_pos) = overflow.iter().position(|id| *id == active_id)
            && let Some(last_visible) = visible.last_mut()
        {
            let displaced = std::mem::replace(last_visible, active_id);
            overflow.remove(overflow_pos);
            overflow.insert(0, displaced);
        }
        (visible, overflow)
    }

    fn record_active(&mut self, id: u64) {
        self.active = Some(id);
        self.mru.retain(|item| *item != id);
        self.mru.insert(0, id);
    }

    fn pick_fallback(&self, removed_pos: usize) -> Option<u64> {
        for id in &self.mru {
            if self.tabs.iter().any(|t| t.id == *id) {
                return Some(*id);
            }
        }
        let fallback_idx = removed_pos.min(self.tabs.len().saturating_sub(1));
        self.tabs.get(fallback_idx).map(|t| t.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(id: u64, label: &str, pinned: bool, dirty: bool) -> ManagedTab {
        ManagedTab {
            id,
            label: label.to_owned(),
            pinned,
            dirty,
        }
    }

    #[test]
    fn closing_active_tab_falls_back_to_mru_order() {
        let mut state = TabBarState::new();
        state.open(tab(1, "a.rs", false, false));
        state.open(tab(2, "b.rs", false, false));
        state.open(tab(3, "c.rs", false, false));
        assert!(state.activate(1));
        assert!(state.activate(3));
        assert_eq!(
            state.close(3, false),
            CloseTabOutcome::Closed {
                id: 3,
                next_active: Some(1)
            }
        );
        assert_eq!(state.active(), Some(1));
    }

    #[test]
    fn guards_pinned_and_dirty_tabs_and_handles_batch_closes() {
        let mut state = TabBarState::new();
        state.open(tab(1, "main.rs", true, false));
        state.open(tab(2, "lib.rs", false, false));
        state.open(tab(3, "dirty.rs", false, true));
        state.open(tab(4, "extra.rs", false, false));

        assert_eq!(state.close(1, false), CloseTabOutcome::Pinned(1));
        assert_eq!(state.close(3, false), CloseTabOutcome::NeedsConfirm(3));

        let right = state.close_right(2);
        assert_eq!(right.closed, vec![4]);
        assert_eq!(right.skipped_dirty, vec![3]);

        state.open(tab(5, "temp.rs", false, false));
        let others = state.close_others(2);
        assert_eq!(others.closed, vec![5]);
        assert_eq!(others.skipped_dirty, vec![3]);
        assert_eq!(state.active(), Some(2));

        let ids: Vec<u64> = state.tabs().iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![1, 2, 3]);

        assert_eq!(
            state.close(3, true),
            CloseTabOutcome::Closed {
                id: 3,
                next_active: Some(2)
            }
        );
    }

    #[test]
    fn pinning_groups_tabs_and_overflow_keeps_pinned_and_active_visible() {
        let mut state = TabBarState::new();
        state.open(tab(1, "one", false, false));
        state.open(tab(2, "two", false, false));
        state.open(tab(3, "three", false, false));
        state.open(tab(4, "four", false, false));
        assert!(state.set_pinned(3, true));
        let ids: Vec<u64> = state.tabs().iter().map(|t| t.id).collect();
        assert_eq!(ids, vec![3, 1, 2, 4]);

        assert!(state.activate(4));
        let (visible, overflow) = state.split_visible_and_overflow(2);
        assert!(visible.contains(&3));
        assert!(visible.contains(&4));
        assert!(overflow.contains(&2));
    }

    #[test]
    fn overflow_respects_capacity_even_when_pinned_tabs_fill_the_bar() {
        let mut state = TabBarState::new();
        state.open(tab(1, "one", true, false));
        state.open(tab(2, "two", true, false));
        state.open(tab(3, "three", true, false));
        state.open(tab(4, "four", false, false));
        assert_eq!(
            state.split_visible_and_overflow(2),
            (vec![1, 4], vec![2, 3])
        );
        assert!(state.activate(3));
        assert_eq!(
            state.split_visible_and_overflow(2),
            (vec![1, 3], vec![2, 4])
        );
        assert_eq!(
            state.split_visible_and_overflow(0),
            (vec![], vec![1, 2, 3, 4])
        );
    }

    #[test]
    fn closing_others_with_a_missing_anchor_leaves_tabs_open() {
        let mut state = TabBarState::new();
        state.open(tab(1, "one", false, false));
        state.open(tab(2, "two", false, false));
        assert_eq!(state.close_others(99), BatchCloseResult::default());
        assert_eq!(state.active(), Some(2));
        assert_eq!(
            state.tabs().iter().map(|tab| tab.id).collect::<Vec<_>>(),
            [1, 2]
        );
    }
}
