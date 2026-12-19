//! Column visibility preferences with protected required columns.
use eframe::egui::{Checkbox, Ui};
use std::collections::BTreeSet;
/// Column availability and visibility constraints.
#[derive(Clone, Copy, Debug)]
pub struct ColumnChoice<'a> {
    /// Stable unique column ID.
    pub id: u64,
    /// Display column label.
    pub label: &'a str,
    /// Always-visible column, such as identity.
    pub required: bool,
}
/// Normalizes visibility, then shows a chooser for optional columns.
pub fn column_visibility(ui: &mut Ui, columns: &[ColumnChoice<'_>], visible: &mut BTreeSet<u64>) {
    let available: BTreeSet<_> = columns.iter().map(|column| column.id).collect();
    visible.retain(|id| available.contains(id));
    for column in columns {
        if column.required {
            visible.insert(column.id);
        }
        let mut checked = visible.contains(&column.id);
        if ui
            .push_id(column.id, |ui| {
                ui.add_enabled(!column.required, Checkbox::new(&mut checked, column.label))
            })
            .inner
            .changed()
        {
            if checked {
                visible.insert(column.id);
            } else {
                visible.remove(&column.id);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn required_columns_are_restored_and_stale_columns_removed() {
        let columns = [
            ColumnChoice {
                id: 1,
                label: "Name",
                required: true,
            },
            ColumnChoice {
                id: 2,
                label: "Owner",
                required: false,
            },
        ];
        let mut visible = BTreeSet::from([3]);
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            column_visibility(ui, &columns, &mut visible);
        });
        output.textures_delta.clear();
        assert_eq!(visible, BTreeSet::from([1]));
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Owner"))
        );
    }
}
