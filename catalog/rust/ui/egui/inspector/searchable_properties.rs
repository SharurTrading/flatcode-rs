//! Search within a read-only property inspector.
use crate::property_list::{InspectorProperty, property_list};
use eframe::egui::{RichText, TextEdit, Ui};

/// Caller-owned query state.
#[derive(Default, Debug)]
pub struct SearchableProperties {
    query: String,
}

impl SearchableProperties {
    /// Replace the current filter.
    pub fn set_query(&mut self, query: String) {
        self.query = query;
    }

    /// Renders the search field and matching properties in source order.
    pub fn show(&mut self, ui: &mut Ui, properties: &[InspectorProperty<'_>]) {
        ui.add(
            TextEdit::singleline(&mut self.query)
                .hint_text("Filter properties")
                .desired_width(f32::INFINITY),
        );
        let query = self.query.to_lowercase();
        let matches: Vec<_> = properties
            .iter()
            .copied()
            .filter(|field| {
                let label = field.label.to_lowercase();
                let value = field.value.to_lowercase();
                query
                    .split_whitespace()
                    .all(|word| label.contains(word) || value.contains(word))
            })
            .collect();
        if matches.is_empty() {
            ui.label(RichText::new("No matching properties").weak());
        } else {
            property_list(ui, &matches);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn renders_name_and_value_matches_without_unmatched_properties() {
        let fields = [
            InspectorProperty {
                label: "Path",
                value: "/src/main.rs",
                monospace: true,
            },
            InspectorProperty {
                label: "Owner",
                value: "Ada",
                monospace: false,
            },
        ];
        let mut inspector = SearchableProperties::default();
        inspector.set_query("PATH main".into());
        let mut output =
            Context::default().run_ui(RawInput::default(), |ui| inspector.show(ui, &fields));
        output.textures_delta.clear();
        let rendered = |value| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == value))
        };
        assert!(rendered("/src/main.rs"));
        assert!(!rendered("Owner"));
    }
}
