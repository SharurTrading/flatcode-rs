//! One-to-one assignment editor for mapping incoming fields.
use eframe::egui::{ComboBox, RichText, Ui};
use std::collections::{BTreeMap, BTreeSet};
/// Target field.
#[derive(Clone, Copy, Debug)]
pub struct MappingTarget<'a> {
    /// Unique target ID.
    pub id: u64,
    /// Field label.
    pub label: &'a str,
    /// Whether the field needs a mapping.
    pub required: bool,
}
/// Available source field.
#[derive(Clone, Copy, Debug)]
pub struct MappingSource<'a> {
    /// Unique source ID.
    pub id: u64,
    /// Field label.
    pub label: &'a str,
}
/// Reconciles invalid mappings and renders available source choices.
///
/// Duplicate source assignments are resolved in target ID order. Returns true when all required targets have a source.
pub fn field_mapping_editor(
    ui: &mut Ui,
    targets: &[MappingTarget<'_>],
    sources: &[MappingSource<'_>],
    assignments: &mut BTreeMap<u64, u64>,
) -> bool {
    let target_ids: BTreeSet<_> = targets.iter().map(|target| target.id).collect();
    let source_ids: BTreeSet<_> = sources.iter().map(|source| source.id).collect();
    let mut used = BTreeSet::new();
    assignments.retain(|target, source| {
        target_ids.contains(target) && source_ids.contains(source) && used.insert(*source)
    });
    for target in targets {
        ui.label(RichText::new(target.label).strong());
        let old = assignments.get(&target.id).copied();
        let mut selected = old;
        let label = sources
            .iter()
            .find(|source| Some(source.id) == old)
            .map_or("Unmapped", |source| source.label);
        ComboBox::from_id_salt(target.id)
            .selected_text(label)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut selected, None, "Unmapped");
                for source in sources
                    .iter()
                    .filter(|source| !used.contains(&source.id) || old == Some(source.id))
                {
                    ui.selectable_value(&mut selected, Some(source.id), source.label);
                }
            });
        if old != selected {
            if let Some(old) = old {
                used.remove(&old);
            }
            if let Some(new) = selected {
                used.insert(new);
                assignments.insert(target.id, new);
            } else {
                assignments.remove(&target.id);
            }
        }
        if target.required && selected.is_none() {
            ui.label(RichText::new("Required").color(ui.visuals().error_fg_color));
        }
    }
    targets
        .iter()
        .all(|target| !target.required || assignments.contains_key(&target.id))
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn stale_and_duplicate_assignments_leave_missing_required_target() {
        let targets = [
            MappingTarget {
                id: 1,
                label: "Name",
                required: true,
            },
            MappingTarget {
                id: 2,
                label: "Date",
                required: true,
            },
        ];
        let sources = [MappingSource {
            id: 10,
            label: "Header",
        }];
        let mut assignments = BTreeMap::from([(1, 10), (2, 10), (3, 12)]);
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert!(!field_mapping_editor(
                ui,
                &targets,
                &sources,
                &mut assignments
            ));
        });
        output.textures_delta.clear();
        assert_eq!(assignments, BTreeMap::from([(1, 10)]));
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Required"))
        );
    }
}
