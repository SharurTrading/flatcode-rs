//! Read-only property differences for narrow inspectors.
use eframe::egui::{Label, RichText, Ui};

/// One aligned field in two versions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ComparedProperty<'a> {
    /// Field name.
    pub label: &'a str,
    /// Original value, if present.
    pub before: Option<&'a str>,
    /// Proposed value, if present.
    pub after: Option<&'a str>,
}

impl ComparedProperty<'_> {
    /// Whether the field's presence or value changed.
    #[must_use]
    pub fn changed(&self) -> bool {
        self.before != self.after
    }
}

/// Displays only changes when requested, distinguishing missing and empty values.
pub fn property_comparison(ui: &mut Ui, fields: &[ComparedProperty<'_>], changed_only: bool) {
    for field in fields
        .iter()
        .filter(|field| !changed_only || field.changed())
    {
        ui.label(RichText::new(field.label).strong());
        if field.changed() {
            for (caption, value) in [("Before", field.before), ("After", field.after)] {
                ui.label(RichText::new(caption).small().weak());
                ui.add(
                    Label::new(value.unwrap_or("(absent)"))
                        .wrap()
                        .selectable(true),
                );
            }
        } else {
            ui.add(
                Label::new(field.after.unwrap_or("(absent)"))
                    .wrap()
                    .selectable(true),
            );
        }
        ui.separator();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn changed_only_keeps_added_fields_and_hides_unchanged() {
        let fields = [
            ComparedProperty {
                label: "Owner",
                before: Some("Ada"),
                after: Some("Ada"),
            },
            ComparedProperty {
                label: "Access",
                before: None,
                after: Some("read"),
            },
        ];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            property_comparison(ui, &fields, true);
        });
        output.textures_delta.clear();
        let rendered = |value| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == value))
        };
        assert!(!rendered("Owner"));
        for value in ["Access", "Before", "(absent)", "After", "read"] {
            assert!(rendered(value));
        }
    }
    #[test]
    fn removing_empty_value_is_a_change() {
        assert!(
            ComparedProperty {
                label: "Hint",
                before: Some(""),
                after: None
            }
            .changed()
        );
    }
}
