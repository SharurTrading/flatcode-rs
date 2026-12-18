//! Identity-based table selection with toggle and range gestures.

use std::collections::BTreeSet;

/// A row-selection gesture.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionGesture {
    /// Select only this row.
    Replace,
    /// Toggle this row independently.
    Toggle,
    /// Select the inclusive visible range from the previous anchor.
    Range,
}

/// Caller-owned selection, independent of row sort order.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TableSelection {
    selected: BTreeSet<u64>,
    anchor: Option<u64>,
}

impl TableSelection {
    /// Selected stable row identities.
    #[must_use]
    pub const fn selected(&self) -> &BTreeSet<u64> {
        &self.selected
    }

    /// Clears all selected rows and the range anchor.
    pub fn clear(&mut self) {
        self.selected.clear();
        self.anchor = None;
    }

    /// Retains only identities present in the supplied complete row set.
    pub fn retain_rows(&mut self, valid: &BTreeSet<u64>) {
        self.selected.retain(|id| valid.contains(id));
        if self.anchor.is_some_and(|id| !valid.contains(&id)) {
            self.anchor = None;
        }
    }

    /// Applies the gesture using the host's current row order.
    ///
    /// Missing targets are ignored. A missing range anchor starts a new
    /// selection at the clicked row, so filtering or deletion cannot produce
    /// an invalid range. The host chooses when to retain or clear hidden rows.
    pub fn apply(&mut self, rows: &[u64], row: u64, gesture: SelectionGesture) {
        let Some(index) = rows.iter().position(|id| *id == row) else {
            return;
        };
        match gesture {
            SelectionGesture::Replace => {
                self.selected.clear();
                self.selected.insert(row);
                self.anchor = Some(row);
            }
            SelectionGesture::Toggle => {
                if !self.selected.remove(&row) {
                    self.selected.insert(row);
                }
                self.anchor = Some(row);
            }
            SelectionGesture::Range => {
                let anchor = self
                    .anchor
                    .and_then(|anchor| rows.iter().position(|id| *id == anchor));
                let start = anchor.unwrap_or(index);
                self.selected.clear();
                self.selected
                    .extend(rows[start.min(index)..=start.max(index)].iter().copied());
                if anchor.is_none() {
                    self.anchor = Some(row);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn range_toggle_and_removed_rows_update_selected_keys() {
        let mut state = TableSelection::default();
        let rows = [6, 3, 9, 2];
        state.apply(&rows, 3, SelectionGesture::Replace);
        state.apply(&rows, 2, SelectionGesture::Range);
        assert_eq!(state.selected(), &BTreeSet::from([3, 9, 2]));
        state.apply(&rows, 9, SelectionGesture::Toggle);
        assert_eq!(state.selected(), &BTreeSet::from([3, 2]));
        state.apply(&rows, 99, SelectionGesture::Replace);
        assert_eq!(state.selected(), &BTreeSet::from([3, 2]));
        state.retain_rows(&BTreeSet::from([2, 3]));
        state.apply(&[3, 2], 2, SelectionGesture::Range);
        assert_eq!(state.selected(), &BTreeSet::from([2]));
        state.clear();
        assert_eq!(state.selected(), &BTreeSet::new());
    }
}
