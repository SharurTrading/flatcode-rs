//! Search affordance and keyboard launch shortcut for a command palette.

use eframe::egui::{Button, Key, KeyboardShortcut, Modifiers, Response, Ui, vec2};

/// Response from the command launcher.
pub struct CommandLauncherResponse {
    /// Button response for tooltips and focus.
    pub button: Response,
    /// Whether a click or the platform command shortcut requested opening.
    pub requested: bool,
}

/// Shows a search launcher and consumes Command/Ctrl+K once per frame.
///
/// Supply `accept_shortcut` only to the focused workbench, so inactive
/// workbenches cannot intercept a shared keyboard shortcut.
pub fn command_launcher(ui: &mut Ui, accept_shortcut: bool) -> CommandLauncherResponse {
    let shortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
    let shortcut_text = ui.ctx().format_shortcut(&shortcut);
    let button = if ui.available_width() < 210.0 {
        ui.add(Button::new("Find").truncate())
            .on_hover_text(format!("Search commands    {shortcut_text}"))
    } else {
        ui.add(
            Button::new("Search commands")
                .shortcut_text(shortcut_text)
                .min_size(vec2(156.0, 30.0))
                .truncate(),
        )
    };
    let requested = button.clicked()
        || (accept_shortcut && ui.input_mut(|input| input.consume_shortcut(&shortcut)));
    CommandLauncherResponse { button, requested }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, RawInput};

    #[test]
    fn shortcut_requests_once_only_when_accepted() {
        let context = Context::default();
        let mut requested = false;
        let press = Event::Key {
            key: Key::K,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        };
        for (accept_shortcut, events, expected) in [
            (false, vec![press.clone()], false),
            (true, vec![press], true),
            (true, Vec::new(), false),
        ] {
            context
                .run_ui(
                    RawInput {
                        events,
                        ..Default::default()
                    },
                    |ui| {
                        requested = command_launcher(ui, accept_shortcut).requested;
                        assert!(!command_launcher(ui, accept_shortcut).requested);
                    },
                )
                .textures_delta
                .clear();
            assert_eq!(requested, expected);
        }
    }
}
