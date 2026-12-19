//! Shared and differing values for multi-selection inspectors.
use eframe::egui::{Label, RichText, Ui};
/// One field's values across selected records.
#[derive(Clone, Copy, Debug)]
pub struct SelectedProperty<'a> {
    /// Property name.
    pub label: &'a str,
    /// Record values in host selection order; None means missing.
    pub values: &'a [Option<&'a str>],
}
fn display_value<'a>(values: &[Option<&'a str>]) -> &'a str {
    let Some(first) = values.first() else {
        return "No selection";
    };
    if values.iter().all(|value| value == first) {
        first.unwrap_or("(absent)")
    } else {
        "Mixed values"
    }
}
/// Shows each field's common value or an explicit mixed-selection indication.
pub fn selection_properties(ui: &mut Ui, fields: &[SelectedProperty<'_>]) {
    for field in fields {
        ui.label(RichText::new(field.label).small().weak());
        ui.add(
            Label::new(display_value(field.values))
                .selectable(true)
                .wrap(),
        );
        ui.separator();
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn missing_and_empty_values_are_mixed() {
        let fields = [
            SelectedProperty {
                label: "Hint",
                values: &[None, Some("")],
            },
            SelectedProperty {
                label: "Owner",
                values: &[Some("Ada"), Some("Ada")],
            },
        ];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            selection_properties(ui, &fields);
        });
        output.textures_delta.clear();
        for label in ["Mixed values", "Ada"] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            );
        }
    }
    #[test]
    fn distinguishes_no_selection_and_common_absence() {
        assert_eq!(display_value(&[]), "No selection");
        assert_eq!(display_value(&[None, None]), "(absent)");
        assert_eq!(display_value(&[Some(""), Some("")]), "");
    }
}
