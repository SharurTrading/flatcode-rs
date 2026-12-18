//! A wrapping action toolbar for page titles and content controls.

use eframe::egui::{Button, RichText, Ui};

/// Visual emphasis for an action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionEmphasis {
    /// Routine action.
    Normal,
    /// The principal action for the current view.
    Primary,
}

/// Description of a caller-owned action.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolbarAction<'a> {
    /// Stable, unique action identifier.
    pub id: u64,
    /// Visible action name.
    pub label: &'a str,
    /// Optional shortcut or longer explanation.
    pub hint: &'a str,
    /// Whether the action is available.
    pub enabled: bool,
    /// Visual weight.
    pub emphasis: ActionEmphasis,
}

/// Renders actions in order, wrapping at the available width.
///
/// Returns the activated identifier. Disabled actions never emit an event.
pub fn action_toolbar(ui: &mut Ui, actions: &[ToolbarAction<'_>]) -> Option<u64> {
    let mut activated = None;
    ui.horizontal_wrapped(|ui| {
        for action in actions {
            ui.push_id(action.id, |ui| {
                let mut button = Button::new(RichText::new(action.label).strong()).wrap();
                if action.emphasis == ActionEmphasis::Primary {
                    button = button.selected(true);
                }
                if ui
                    .add_enabled(action.enabled, button)
                    .on_hover_text(action.hint)
                    .clicked()
                {
                    activated = Some(action.id);
                }
            });
        }
    });
    activated
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_skips_disabled_actions_and_activates_save() {
        let actions = [
            ToolbarAction {
                id: 1,
                label: "Unavailable",
                hint: "Needs input",
                enabled: false,
                emphasis: ActionEmphasis::Normal,
            },
            ToolbarAction {
                id: 2,
                label: "Save",
                hint: "Save changes",
                enabled: true,
                emphasis: ActionEmphasis::Primary,
            },
        ];
        let context = Context::default();
        let mut activated = None;
        for (events, expected) in [
            (vec![], None),
            (
                vec![Event::Key {
                    key: Key::Tab,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                None,
            ),
            (
                vec![Event::Key {
                    key: Key::Enter,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                Some(2),
            ),
        ] {
            context
                .run_ui(
                    RawInput {
                        events,
                        ..Default::default()
                    },
                    |ui| activated = action_toolbar(ui, &actions),
                )
                .textures_delta
                .clear();
            assert_eq!(activated, expected);
        }
    }
}
