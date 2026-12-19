//! Field differences with combined textual and change filters.
use crate::property_comparison::{ComparedProperty, property_comparison};
use eframe::egui::{RichText, TextEdit, Ui};
/// Local comparison filter settings.
#[derive(Debug, Default)]
pub struct ComparisonFields {
    /// Search query.
    pub query: String,
    /// Hide unchanged fields.
    pub changed_only: bool,
}
impl ComparisonFields {
    /// Renders filters and matching aligned fields.
    pub fn show(&mut self, ui: &mut Ui, fields: &[ComparedProperty<'_>]) {
        ui.add(
            TextEdit::singleline(&mut self.query)
                .hint_text("Filter differences")
                .desired_width(f32::INFINITY),
        );
        ui.checkbox(&mut self.changed_only, "Changed fields only");
        let query = self.query.to_lowercase();
        let fields: Vec<_> = fields
            .iter()
            .copied()
            .filter(|field| {
                (!self.changed_only || field.changed())
                    && query.split_whitespace().all(|word| {
                        [Some(field.label), field.before, field.after]
                            .into_iter()
                            .flatten()
                            .any(|value| value.to_lowercase().contains(word))
                    })
            })
            .collect();
        if fields.is_empty() {
            ui.label(RichText::new("No matching differences").weak());
        }
        property_comparison(ui, &fields, false);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn combined_filters_match_before_or_after_without_unchanged_fields() {
        let fields = [
            ComparedProperty {
                label: "Owner",
                before: Some("Ada"),
                after: Some("Grace"),
            },
            ComparedProperty {
                label: "Contact",
                before: Some("Ada"),
                after: Some("Ada"),
            },
            ComparedProperty {
                label: "State",
                before: Some("Open"),
                after: Some("Closed"),
            },
        ];
        let mut panel = ComparisonFields {
            query: "ada".into(),
            changed_only: true,
        };
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            panel.show(ui, &fields);
        });
        output.textures_delta.clear();
        let rendered = |value| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == value))
        };
        assert!(rendered("Owner"));
        assert!(!rendered("Contact"));
        assert!(!rendered("State"));
    }
}
