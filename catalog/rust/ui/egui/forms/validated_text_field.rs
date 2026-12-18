//! A labelled text input with immediate caller-supplied validation.

use eframe::egui::{Id, Label, Response, RichText, TextEdit, Ui};

/// Presentation text for the field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextFieldLabels<'a> {
    /// Persistent input label.
    pub label: &'a str,
    /// Placeholder text shown when empty.
    pub placeholder: &'a str,
    /// Supplemental guidance shown when valid.
    pub guidance: &'a str,
}

/// Field edit response and current validation message.
pub struct ValidatedTextResponse {
    /// Native text-edit interaction response.
    pub edit: Response,
    /// Validation message, when the current value is invalid.
    pub error: Option<String>,
}

/// Shows a full-width input and validates the resulting text in the same frame.
///
/// The host supplies validation and owns the text. Existing invalid values
/// remain editable, and rendering never silently changes the value.
pub fn validated_text_field(
    ui: &mut Ui,
    id: Id,
    labels: TextFieldLabels<'_>,
    value: &mut String,
    validate: impl FnOnce(&str) -> Option<String>,
) -> ValidatedTextResponse {
    let label = ui.label(RichText::new(labels.label).strong());
    let edit = ui
        .add(
            TextEdit::singleline(value)
                .id(id)
                .hint_text(labels.placeholder)
                .desired_width(ui.available_width()),
        )
        .labelled_by(label.id);
    let error = validate(value);
    if let Some(message) = &error {
        ui.add(
            Label::new(
                RichText::new(message)
                    .small()
                    .color(ui.visuals().error_fg_color),
            )
            .wrap(),
        );
    } else if !labels.guidance.is_empty() {
        ui.add(Label::new(RichText::new(labels.guidance).small().weak()).wrap());
    }
    ValidatedTextResponse { edit, error }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, RawInput};

    #[test]
    fn editing_required_value_clears_validation_error() {
        let ctx = Context::default();
        let mut value = String::new();
        let labels = TextFieldLabels {
            label: "Name",
            placeholder: "Enter name",
            guidance: "Shown in the list",
        };
        let mut result = None;
        for (events, expected) in [
            (vec![], Some("Required")),
            (vec![Event::Text("Atlas".into())], None),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let response =
                        validated_text_field(ui, Id::unique("name"), labels, &mut value, |value| {
                            value.is_empty().then(|| String::from("Required"))
                        });
                    response.edit.request_focus();
                    result = response.error;
                },
            )
            .textures_delta
            .clear();
            assert_eq!(result.as_deref(), expected);
        }
        assert_eq!(value, "Atlas");
    }
}
