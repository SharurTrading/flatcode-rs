//! Current draft validation summary for submission gating.
use eframe::egui::{Label, RichText, Ui};
/// Severity of a current draft validation message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValidationLevel {
    /// Prevent submission.
    Blocking,
    /// Inform without blocking.
    Warning,
}
/// A validation result scoped to a draft.
#[derive(Clone, Copy, Debug)]
pub struct ValidationMessage<'a> {
    /// Whether it blocks submission.
    pub level: ValidationLevel,
    /// User-facing message.
    pub message: &'a str,
}
/// Shows messages and returns true only if no blocking errors are present.
pub fn validation_gate(ui: &mut Ui, messages: &[ValidationMessage<'_>]) -> bool {
    for entry in messages {
        let (label, color) = match entry.level {
            ValidationLevel::Blocking => ("Required", ui.visuals().error_fg_color),
            ValidationLevel::Warning => ("Warning", ui.visuals().warn_fg_color),
        };
        ui.label(RichText::new(label).small().color(color));
        ui.add(Label::new(entry.message).wrap());
    }
    !messages
        .iter()
        .any(|entry| entry.level == ValidationLevel::Blocking)
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn warnings_do_not_block_and_errors_are_explicitly_rendered() {
        let context = Context::default();
        let warning = ValidationMessage {
            level: ValidationLevel::Warning,
            message: "Optional date omitted",
        };
        let error = ValidationMessage {
            level: ValidationLevel::Blocking,
            message: "Name is required",
        };
        for (messages, ready) in [(&[warning][..], true), (&[warning, error][..], false)] {
            let mut output = context.run_ui(RawInput::default(), |ui| {
                assert_eq!(validation_gate(ui, messages), ready);
            });
            output.textures_delta.clear();
            assert_eq!(
                output.shapes.iter().any(
                    |s| matches!(&s.shape,Shape::Text(t) if t.galley.text()=="Name is required")
                ),
                !ready
            );
        }
    }
}
