//! Stable table column descriptions and a visibility picker.

use eframe::egui::{Checkbox, Id, Ui};
use std::{collections::BTreeSet, num::NonZeroU16};

/// Presentation of one caller-defined table column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TableColumn<'a> {
    /// Stable column ID.
    pub id: u64,
    /// Visible header label.
    pub label: &'a str,
    /// Column width in logical points.
    pub width: NonZeroU16,
    /// Whether sorting is available for this column.
    pub sortable: bool,
}

/// State of hidden table columns. Empty state shows every column.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct TableColumns {
    hidden: BTreeSet<u64>,
}

impl TableColumns {
    /// Returns whether the column is visible.
    #[must_use]
    pub fn visible(&self, id: u64) -> bool {
        !self.hidden.contains(&id)
    }

    /// Reconciles visibility with the current complete set of columns.
    ///
    /// Removed IDs are forgotten. If no remaining column is visible, the
    /// first column becomes visible. Returns whether visibility changed.
    pub fn reconcile(&mut self, columns: &[TableColumn<'_>]) -> bool {
        let previous = self.hidden.len();
        self.hidden
            .retain(|id| columns.iter().any(|column| column.id == *id));
        if let Some(first) = columns.first()
            && columns.iter().all(|column| !self.visible(column.id))
        {
            self.hidden.remove(&first.id);
        }
        previous != self.hidden.len()
    }

    /// Changes visibility, retaining at least one visible column when the
    /// supplied complete column list is nonempty.
    pub fn set_visible(&mut self, columns: &[TableColumn<'_>], id: u64, visible: bool) -> bool {
        if !columns.iter().any(|column| column.id == id) {
            return false;
        }
        if visible {
            self.hidden.remove(&id)
        } else if columns
            .iter()
            .any(|column| column.id != id && self.visible(column.id))
        {
            self.hidden.insert(id)
        } else {
            false
        }
    }
}

/// Shows the column visibility picker and reports any accepted change.
///
/// Pass all current columns with stable unique IDs. The caller provides the
/// resulting visible column list to its table.
pub fn table_columns(
    ui: &mut Ui,
    id: Id,
    columns: &[TableColumn<'_>],
    state: &mut TableColumns,
) -> bool {
    let mut changed = state.reconcile(columns);
    ui.push_id(id, |ui| {
        ui.menu_button("Columns", |ui| {
            for column in columns {
                ui.push_id(column.id, |ui| {
                    let mut visible = state.visible(column.id);
                    let enabled = !visible
                        || columns
                            .iter()
                            .any(|other| other.id != column.id && state.visible(other.id));
                    if ui
                        .add_enabled(enabled, Checkbox::new(&mut visible, column.label))
                        .changed()
                    {
                        changed |= state.set_visible(columns, column.id, visible);
                    }
                });
            }
        });
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn prevents_hiding_last_column_and_reconciles_removed_columns() {
        let columns = [
            TableColumn {
                id: 1,
                label: "Name",
                width: NonZeroU16::MIN,
                sortable: true,
            },
            TableColumn {
                id: 2,
                label: "Value",
                width: NonZeroU16::MIN,
                sortable: false,
            },
        ];
        let mut state = TableColumns::default();
        assert!(state.set_visible(&columns, 1, false));
        assert!(!state.set_visible(&columns, 2, false));
        assert!(!state.set_visible(&columns, 99, true));
        assert!(state.visible(2));
        Context::default()
            .run_ui(RawInput::default(), |ui| {
                assert!(!table_columns(
                    ui,
                    Id::unique("columns"),
                    &columns,
                    &mut state
                ));
            })
            .textures_delta
            .clear();
        assert!(state.set_visible(&columns, 1, true));
        assert!(state.set_visible(&columns, 2, false));
        assert!(state.visible(1));
        assert!(!state.visible(2));
        assert!(state.reconcile(&columns[1..]));
        assert!(state.visible(2));
    }
}
