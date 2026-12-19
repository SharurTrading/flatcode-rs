//! Stable-identity cursor for keyboard-navigated visible results.
/// A cursor over caller-owned, unique visible IDs.
#[derive(Default, Debug)]
pub struct SelectionCursor {
    selected: Option<u64>,
}
impl SelectionCursor {
    /// Selects a visible ID, leaving previous selection unchanged on failure.
    pub fn select(&mut self, visible: &[u64], id: u64) -> bool {
        if !visible.contains(&id) {
            return false;
        }
        self.selected = Some(id);
        true
    }
    /// Retains the active ID if present; otherwise selects the first visible ID.
    pub fn reconcile(&mut self, visible: &[u64]) {
        if !self.selected.is_some_and(|id| visible.contains(&id)) {
            self.selected = visible.first().copied();
        }
    }
    /// Advances by one visible result, clamping at the end.
    pub fn move_next(&mut self, visible: &[u64]) {
        self.reconcile(visible);
        if let Some(index) = visible.iter().position(|id| Some(*id) == self.selected) {
            self.selected = visible
                .get(index.saturating_add(1))
                .copied()
                .or(self.selected);
        }
    }
    /// Moves back by one visible result, clamping at the beginning.
    pub fn move_previous(&mut self, visible: &[u64]) {
        self.reconcile(visible);
        if let Some(index) = visible.iter().position(|id| Some(*id) == self.selected) {
            self.selected = visible.get(index.saturating_sub(1)).copied();
        }
    }
    /// Active visible identity after reconciliation.
    #[must_use]
    pub const fn selected(&self) -> Option<u64> {
        self.selected
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reordering_preserves_identity_and_keyboard_movement_uses_new_order() {
        let mut cursor = SelectionCursor::default();
        assert!(cursor.select(&[1, 2, 3], 2));
        cursor.reconcile(&[3, 2, 1]);
        assert_eq!(cursor.selected(), Some(2));
        cursor.move_next(&[3, 2, 1]);
        cursor.move_next(&[3, 2, 1]);
        assert_eq!(cursor.selected(), Some(1));
        cursor.move_previous(&[3, 2, 1]);
        assert_eq!(cursor.selected(), Some(2));
    }
    #[test]
    fn removal_falls_back_and_empty_results_clear_selection() {
        let mut cursor = SelectionCursor::default();
        cursor.select(&[5, 6], 6);
        cursor.reconcile(&[5]);
        assert_eq!(cursor.selected(), Some(5));
        cursor.reconcile(&[]);
        assert_eq!(cursor.selected(), None);
    }
}
