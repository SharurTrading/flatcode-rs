//! Side-by-side choices for unresolved field differences.
use crate::conflict_choices::{ConflictChoice, ConflictChoices};
use eframe::egui::{Label, RichText, Ui};
/// Two competing field values.
#[derive(Clone, Copy, Debug)]
pub struct ConflictField<'a> {
    /// Stable conflict identity.
    pub id: u64,
    /// Field name.
    pub label: &'a str,
    /// Local value.
    pub local: &'a str,
    /// Incoming value.
    pub incoming: &'a str,
}
/// Displays all conflicts, returning true once all have explicit choices.
pub fn conflict_review(
    ui: &mut Ui,
    fields: &[ConflictField<'_>],
    state: &mut ConflictChoices,
) -> bool {
    state.reconcile(fields.iter().map(|field| field.id));
    let remaining = state.unresolved();
    ui.label(RichText::new(format!("{remaining} unresolved")).weak());
    for field in fields {
        ui.push_id(field.id, |ui| {
            ui.label(RichText::new(field.label).strong());
            for (choice, caption, value) in [
                (ConflictChoice::Local, "Keep local", field.local),
                (ConflictChoice::Incoming, "Use incoming", field.incoming),
            ] {
                if ui
                    .selectable_label(state.choice(field.id) == Some(choice), caption)
                    .clicked()
                {
                    state.choose(field.id, choice);
                }
                ui.indent(caption, |ui| {
                    ui.add(Label::new(value).wrap().selectable(true));
                });
            }
            ui.separator();
        });
    }
    state.unresolved() == 0
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn completeness_requires_choice_for_each_current_conflict() {
        let fields = [ConflictField {
            id: 1,
            label: "Name",
            local: "Old",
            incoming: "New",
        }];
        let ctx = Context::default();
        let mut state = ConflictChoices::default();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            assert!(!conflict_review(ui, &fields, &mut state));
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="1 unresolved"))
        );
        state.choose(1, ConflictChoice::Incoming);
        ctx.run_ui(RawInput::default(), |ui| {
            assert!(conflict_review(ui, &fields, &mut state));
        })
        .textures_delta
        .clear();
    }
}
