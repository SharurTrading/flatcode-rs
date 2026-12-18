//! A compact actionable validation summary for a multi-field form.

use eframe::egui::{Button, Frame, Id, RichText, Stroke, Ui};

/// Validation message linked to a host field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldError<'a> {
    /// Stable ID for the field's text input or destination.
    pub field: Id,
    /// Human-readable field name.
    pub label: &'a str,
    /// Validation error.
    pub message: &'a str,
}

/// Shows present validation errors and requests focus on an activated field.
///
/// The host supplies field ordering and messages. An empty error list
/// occupies no space. Each field ID must refer to a stable focusable widget.
pub fn form_errors(ui: &mut Ui, errors: &[FieldError<'_>]) -> Option<Id> {
    if errors.is_empty() {
        return None;
    }
    let color = ui.visuals().error_fg_color;
    let mut focused = None;
    Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(Stroke::new(1.0, color))
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.label(
                RichText::new("Review the following fields")
                    .strong()
                    .color(color),
            );
            for error in errors {
                ui.push_id(error.field, |ui| {
                    if ui
                        .add(
                            Button::new(format!("{} — {}", error.label, error.message))
                                .frame(false)
                                .wrap(),
                        )
                        .clicked()
                    {
                        focused = Some(error.field);
                    }
                });
            }
        });
    if let Some(field) = focused {
        ui.memory_mut(|memory| memory.request_focus(field));
    }
    focused
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_activation_focuses_invalid_field() {
        let ctx = Context::default();
        let errors = [FieldError {
            field: Id::unique("email"),
            label: "Email",
            message: "Required",
        }];
        let mut focused = None;
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        for (events, expected) in [
            (vec![], None),
            (vec![press(Key::Tab)], None),
            (vec![press(Key::Enter)], Some(errors[0].field)),
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    assert_eq!(form_errors(ui, &[]), None);
                    focused = form_errors(ui, &errors);
                },
            )
            .textures_delta
            .clear();
            assert_eq!(focused, expected);
        }
        assert_eq!(
            ctx.memory(eframe::egui::Memory::focused),
            Some(errors[0].field)
        );
    }
}
