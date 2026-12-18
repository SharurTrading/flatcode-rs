//! An integer field preserving incomplete or invalid text during editing.

use std::ops::RangeInclusive;

use eframe::egui::{Id, Label, Response, RichText, TextEdit, Ui};

/// Reason the current integer input is invalid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NumericFieldError {
    /// Text is empty or cannot be represented as an integer.
    InvalidInteger,
    /// The integer is outside the host-supplied inclusive range.
    OutOfRange,
}

/// Current edit response and parsed value.
pub struct NumericFieldResponse {
    /// Text input interaction.
    pub edit: Response,
    /// Parsed integer, or the current validation error.
    pub value: Result<i64, NumericFieldError>,
}

fn parse_value(text: &str, range: &RangeInclusive<i64>) -> Result<i64, NumericFieldError> {
    let value = text
        .trim()
        .parse::<i64>()
        .map_err(|_| NumericFieldError::InvalidInteger)?;
    if range.contains(&value) {
        Ok(value)
    } else {
        Err(NumericFieldError::OutOfRange)
    }
}

/// Edits integer text and reports parsing and range validation.
///
/// The host supplies a nonempty inclusive range and decides when to commit.
/// No value is clamped or substituted when parsing or validation fails.
pub fn numeric_field(
    ui: &mut Ui,
    id: Id,
    label: &str,
    text: &mut String,
    range: RangeInclusive<i64>,
) -> NumericFieldResponse {
    let label_response = ui.label(RichText::new(label).strong());
    let edit = ui
        .add(
            TextEdit::singleline(text)
                .id(id)
                .desired_width(ui.available_width()),
        )
        .labelled_by(label_response.id);
    let value = parse_value(text, &range);
    if let Err(error) = value {
        let message = match error {
            NumericFieldError::InvalidInteger => String::from("Enter a whole number."),
            NumericFieldError::OutOfRange => {
                format!("Enter a value from {} to {}.", range.start(), range.end())
            }
        };
        ui.add(
            Label::new(
                RichText::new(message)
                    .color(ui.visuals().error_fg_color)
                    .small(),
            )
            .wrap(),
        );
    }
    NumericFieldResponse { edit, value }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn reports_integer_and_range_errors_without_changing_input() {
        let ctx = Context::default();
        for (input, expected) in [
            ("-", Err(NumericFieldError::InvalidInteger)),
            (
                "9223372036854775808",
                Err(NumericFieldError::InvalidInteger),
            ),
            (" -20 ", Ok(-20)),
            ("101", Err(NumericFieldError::OutOfRange)),
            ("100", Ok(100)),
        ] {
            let mut text = input.to_owned();
            ctx.run_ui(RawInput::default(), |ui| {
                let response =
                    numeric_field(ui, Id::unique("count"), "Count", &mut text, -20..=100);
                assert_eq!(response.value, expected);
            })
            .textures_delta
            .clear();
            assert_eq!(text, input);
        }
    }
}
