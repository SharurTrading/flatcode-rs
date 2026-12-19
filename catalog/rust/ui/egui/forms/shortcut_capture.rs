//! Explicit, focus-scoped shortcut recorder for preference forms.
use eframe::egui::{Event, Id, Key, KeyboardShortcut, RichText, Sense, Ui};
/// Local shortcut recording state.
#[derive(Default, Debug)]
pub struct ShortcutCapture {
    recording: bool,
}
impl ShortcutCapture {
    /// Displays the current binding and starts recording on request.
    /// Escape or leaving the recorder's focus cancels without returning a binding.
    pub fn show(
        &mut self,
        ui: &mut Ui,
        id: Id,
        current: KeyboardShortcut,
    ) -> Option<KeyboardShortcut> {
        if !self.recording {
            let label = ui.ctx().format_shortcut(&current);
            let button = ui.button(label).on_hover_text("Record shortcut");
            ui.interact(button.rect, id, Sense::focusable_noninteractive());
            if button.clicked() {
                self.recording = true;
                ui.memory_mut(|memory| memory.request_focus(id));
            }
            return None;
        }
        if !ui.memory(|memory| memory.has_focus(id)) {
            self.recording = false;
            return None;
        }
        let label = ui.label(RichText::new("Press shortcut · Esc to cancel").weak());
        ui.interact(label.rect, id, Sense::focusable_noninteractive());
        let event = ui.input_mut(|input| {
            let index = input.events.iter().position(|event| {
                matches!(
                    event,
                    Event::Key {
                        pressed: true,
                        repeat: false,
                        ..
                    }
                )
            })?;
            let Event::Key { key, modifiers, .. } = input.events.remove(index) else {
                return None;
            };
            Some((key, modifiers))
        });
        let (key, modifiers) = event?;
        self.recording = false;
        ui.memory_mut(|memory| memory.surrender_focus(id));
        (key != Key::Escape).then(|| KeyboardShortcut::new(modifiers, key))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Modifiers, PointerButton, RawInput, Shape};
    #[test]
    fn clicking_recorder_retains_focus_across_idle_frame_and_captures_key() {
        let ctx = Context::default();
        let id = Id::unique("record");
        let old = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
        let mut capture = ShortcutCapture::default();
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            assert_eq!(capture.show(ui, id, old), None);
        });
        output.textures_delta.clear();
        let label = ctx.format_shortcut(&old);
        let center = output
            .shapes
            .iter()
            .find_map(|item| match &item.shape {
                Shape::Text(text) if text.galley.text() == label => {
                    Some(text.pos + text.galley.rect.center().to_vec2())
                }
                _ => None,
            })
            .unwrap();
        for pressed in [true, false] {
            ctx.run_ui(
                RawInput {
                    events: vec![
                        Event::PointerMoved(center),
                        Event::PointerButton {
                            pos: center,
                            button: PointerButton::Primary,
                            pressed,
                            modifiers: Modifiers::NONE,
                        },
                    ],
                    ..Default::default()
                },
                |ui| {
                    assert_eq!(capture.show(ui, id, old), None);
                },
            )
            .textures_delta
            .clear();
        }
        assert!(capture.recording);
        ctx.run_ui(RawInput::default(), |ui| {
            assert_eq!(capture.show(ui, id, old), None);
        })
        .textures_delta
        .clear();
        assert!(capture.recording);
        ctx.run_ui(
            RawInput {
                events: vec![Event::Key {
                    key: Key::K,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::ALT,
                }],
                ..Default::default()
            },
            |ui| {
                assert_eq!(
                    capture.show(ui, id, old),
                    Some(KeyboardShortcut::new(Modifiers::ALT, Key::K))
                );
            },
        )
        .textures_delta
        .clear();
        assert!(!capture.recording);
    }

    #[test]
    fn recorder_cancels_escape_and_returns_only_focused_shortcut() {
        let ctx = Context::default();
        let id = Id::unique("record");
        let old = KeyboardShortcut::new(Modifiers::COMMAND, Key::O);
        let mut capture = ShortcutCapture::default();
        for key in [Key::Escape, Key::K] {
            capture.recording = true;
            ctx.memory_mut(|memory| memory.request_focus(id));
            ctx.run_ui(
                RawInput {
                    events: vec![Event::Key {
                        key,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::COMMAND,
                    }],
                    ..Default::default()
                },
                |ui| {
                    assert_eq!(
                        capture.show(ui, id, old),
                        (key != Key::Escape)
                            .then(|| KeyboardShortcut::new(Modifiers::COMMAND, key))
                    );
                },
            )
            .textures_delta
            .clear();
            assert!(!capture.recording);
        }
    }
}
