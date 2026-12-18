//! Inspectable label/value pairs with optional monospace values.

use eframe::egui::{Label, RichText, Ui};

/// A caller-supplied read-only property.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InspectorProperty<'a> {
    /// Field label.
    pub label: &'a str,
    /// Display value.
    pub value: &'a str,
    /// Use monospace for paths, identifiers or code.
    pub monospace: bool,
}

/// Displays properties in a compact, stacked layout suitable for narrow panes.
///
/// Values wrap and remain selectable for inspection and copying.
pub fn property_list(ui: &mut Ui, properties: &[InspectorProperty<'_>]) {
    for property in properties {
        ui.label(RichText::new(property.label).small().weak());
        let value = RichText::new(property.value);
        let value = if property.monospace {
            value.monospace()
        } else {
            value
        };
        ui.add(Label::new(value).selectable(true).wrap());
        ui.add_space(4.0);
        ui.separator();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Pos2, RawInput, Rect, Shape, vec2};

    #[test]
    fn renders_labels_and_values_on_narrow_panel() {
        let properties = [
            InspectorProperty {
                label: "Path",
                value: "very/long/workspace/location",
                monospace: true,
            },
            InspectorProperty {
                label: "State",
                value: "Draft",
                monospace: false,
            },
        ];
        let mut output = Context::default().run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(150.0, 240.0))),
                ..Default::default()
            },
            |ui| property_list(ui, &properties),
        );
        output.textures_delta.clear();
        for value in ["Path", "very/long/workspace/location", "State", "Draft"] {
            assert!(output.shapes.iter().any(
                |item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == value)
            ));
        }
    }
}
