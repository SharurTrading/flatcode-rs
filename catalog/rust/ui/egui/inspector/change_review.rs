//! Individually included proposed changes.
use eframe::egui::{Label, RichText, Ui};
use std::collections::BTreeSet;

/// A proposed change to review.
#[derive(Clone, Copy, Debug)]
pub struct ReviewChange<'a> {
    /// Stable unique change ID.
    pub id: u64,
    /// Visible change title.
    pub label: &'a str,
    /// Change explanation or preview.
    pub detail: &'a str,
}

/// Reconciles inclusion with current proposals and displays independent selections.
pub fn change_review(ui: &mut Ui, changes: &[ReviewChange<'_>], included: &mut BTreeSet<u64>) {
    let valid: BTreeSet<_> = changes.iter().map(|change| change.id).collect();
    included.retain(|id| valid.contains(id));
    for change in changes {
        ui.push_id(change.id, |ui| {
            let mut selected = included.contains(&change.id);
            if ui.checkbox(&mut selected, change.label).changed() {
                if selected {
                    included.insert(change.id);
                } else {
                    included.remove(&change.id);
                }
            }
            ui.indent("detail", |ui| {
                ui.add(
                    Label::new(RichText::new(change.detail).small())
                        .wrap()
                        .selectable(true),
                );
            });
            ui.separator();
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn obsolete_proposals_are_removed_without_implicitly_including_new_ones() {
        let changes = [
            ReviewChange {
                id: 1,
                label: "Rename field",
                detail: "Old → New",
            },
            ReviewChange {
                id: 3,
                label: "Add column",
                detail: "Date",
            },
        ];
        let mut included = BTreeSet::from([1, 2]);
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            change_review(ui, &changes, &mut included);
        });
        output.textures_delta.clear();
        assert_eq!(included, BTreeSet::from([1]));
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Old → New"))
        );
    }
}
