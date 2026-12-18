//! An inline empty view with an optional, caller-handled recovery action.

use eframe::egui::{Button, Frame, Response, RichText, Ui};

/// Shows a descriptive empty state in a quiet, theme-aware panel.
///
/// Supply a heading that names the condition and a detail that explains it.
/// When `action_label` is present, the returned response lets the caller handle
/// activation using egui's standard pointer and keyboard controls.
/// Absence of an action returns `None`. The component never performs recovery itself.
pub fn empty_state(
    ui: &mut Ui,
    heading: &str,
    detail: &str,
    action_label: Option<&str>,
) -> Option<Response> {
    Frame::new()
        .fill(ui.visuals().faint_bg_color)
        .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
        .corner_radius(8)
        .inner_margin(12)
        .show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(heading).heading().strong());
                ui.label(detail);
                action_label.map(|label| {
                    ui.add_space(6.0);
                    ui.add(Button::new(label).wrap())
                })
            })
            .inner
        })
        .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2, Visuals};

    fn frame(context: &Context, action: Option<&str>, events: Vec<Event>) -> Option<Response> {
        let mut response = None;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(170.0, 240.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                response = empty_state(ui, "No matching results", "Try a shorter query.", action);
            },
        );
        output.textures_delta.clear();
        response
    }

    #[test]
    fn optional_action_fits_and_responds_to_keyboard_in_both_themes() {
        for visuals in [Visuals::light(), Visuals::dark()] {
            let context = Context::default();
            context.set_visuals(visuals);
            assert!(frame(&context, None, Vec::new()).is_none());

            let action = frame(&context, Some("Reset filters"), Vec::new()).expect("action");
            assert!(!action.clicked());
            assert!(action.enabled());
            assert!(action.rect.right() <= 170.0);
            action.request_focus();
            let action = frame(
                &context,
                Some("Reset filters"),
                vec![Event::Key {
                    key: Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
            )
            .expect("action");
            assert!(action.clicked());
            assert!(frame(&context, None, Vec::new()).is_none());
        }
    }
}
