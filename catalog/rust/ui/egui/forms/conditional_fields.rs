//! Read-only overview of effective and ignored settings.
use eframe::egui::{Button, Label, RichText, Ui};
/// Caller-evaluated field applicability.
#[derive(Clone, Copy, Debug)]
pub struct ConditionalField<'a> {
    /// Stable unique field ID.
    pub id: u64,
    /// Visible setting name.
    pub label: &'a str,
    /// Display value.
    pub value: &'a str,
    /// Explanation when inactive, or None when active.
    pub inactive_reason: Option<&'a str>,
}
/// Renders every field with its applicability and emits a field inspection request.
pub fn conditional_fields(ui: &mut Ui, fields: &[ConditionalField<'_>]) -> Option<u64> {
    let mut open = None;
    for field in fields {
        ui.push_id(field.id, |ui| {
            if ui.add(Button::new(field.label).frame(false)).clicked() {
                open = Some(field.id);
            }
            ui.indent("value", |ui| {
                ui.add(Label::new(field.value).wrap().selectable(true));
                if let Some(reason) = field.inactive_reason {
                    ui.label(RichText::new("Ignored").small().weak());
                    ui.add(Label::new(RichText::new(reason).small().weak()).wrap());
                }
            });
            ui.separator();
        });
    }
    open
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn ignored_fields_retain_values_and_explain_applicability() {
        let fields = [ConditionalField {
            id: 7,
            label: "Host",
            value: "localhost",
            inactive_reason: Some("Offline mode"),
        }];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(conditional_fields(ui, &fields), None);
        });
        output.textures_delta.clear();
        for label in ["localhost", "Ignored", "Offline mode"] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            );
        }
    }
}
