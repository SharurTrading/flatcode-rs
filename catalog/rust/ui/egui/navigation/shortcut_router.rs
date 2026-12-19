//! Ordered keyboard command dispatch for host-defined shortcut scopes.
use eframe::egui::{Context, KeyboardShortcut};

/// A scoped keyboard binding.
#[derive(Clone, Copy, Debug)]
pub struct ShortcutAction {
    /// Host command identity.
    pub id: u64,
    /// Keyboard stroke.
    pub shortcut: KeyboardShortcut,
    /// Whether the command may currently execute.
    pub enabled: bool,
}

/// Emits the first enabled matching binding in caller precedence order.
///
/// Does not consume keys while suspended or for disabled bindings.
#[must_use]
pub fn shortcut_router(ctx: &Context, actions: &[ShortcutAction], suspended: bool) -> Option<u64> {
    if suspended {
        return None;
    }
    ctx.input_mut(|input| {
        actions
            .iter()
            .find(|action| action.enabled && input.consume_shortcut(&action.shortcut))
            .map(|action| action.id)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers, RawInput};
    #[test]
    fn disabled_and_suspended_routes_leave_input_for_enabled_command() {
        let ctx = Context::default();
        let stroke = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
        let actions = [
            ShortcutAction {
                id: 1,
                shortcut: stroke,
                enabled: false,
            },
            ShortcutAction {
                id: 2,
                shortcut: stroke,
                enabled: true,
            },
        ];
        ctx.run_ui(
            RawInput {
                events: vec![Event::Key {
                    key: Key::K,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::COMMAND,
                }],
                ..Default::default()
            },
            |ui| {
                assert_eq!(shortcut_router(ui.ctx(), &actions, true), None);
                assert_eq!(shortcut_router(ui.ctx(), &actions, false), Some(2));
                assert_eq!(shortcut_router(ui.ctx(), &actions, false), None);
            },
        )
        .textures_delta
        .clear();
    }
}
