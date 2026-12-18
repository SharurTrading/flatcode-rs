//! Caller-owned editable key/value rows with explicit structural requests.

use eframe::egui::{Id, RichText, TextEdit, Ui};

/// One editable row with a stable identity.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyValueRow {
    /// Stable unique row ID.
    pub id: u64,
    /// Key text.
    pub key: String,
    /// Value text.
    pub value: String,
}

/// A requested structural change to the host row collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyValueEvent {
    /// Request a fresh row.
    Add,
    /// Request removal of the given row.
    Remove(u64),
}

/// Text changes and structural requests emitted by the editor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KeyValueResponse {
    /// Whether an existing row's text changed.
    pub changed: bool,
    /// A structural change that the host should apply.
    pub event: Option<KeyValueEvent>,
}

/// Edits key/value text in order and emits explicit add and remove requests.
///
/// The host assigns row IDs and validates keys and values. Narrow layouts
/// stack fields. Structural changes are never performed by the widget.
pub fn key_value_editor(ui: &mut Ui, id: Id, rows: &mut [KeyValueRow]) -> KeyValueResponse {
    let mut result = KeyValueResponse::default();
    ui.push_id(id, |ui| {
        for row in rows {
            ui.push_id(row.id, |ui| {
                ui.group(|ui| {
                    ui.horizontal_wrapped(|ui| {
                        let key = ui.add(
                            TextEdit::singleline(&mut row.key)
                                .hint_text("Key")
                                .desired_width(120.0),
                        );
                        let value = ui.add(
                            TextEdit::singleline(&mut row.value)
                                .hint_text("Value")
                                .desired_width(180.0),
                        );
                        result.changed |= key.changed() || value.changed();
                        if ui.button("Remove").clicked() {
                            result.event = Some(KeyValueEvent::Remove(row.id));
                        }
                    });
                });
            });
        }
        if ui.button(RichText::new("+ Add row").strong()).clicked() {
            result.event = Some(KeyValueEvent::Add);
        }
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn keyboard_activation_requests_removal_without_mutating_row() {
        let ctx = Context::default();
        let mut rows = [KeyValueRow {
            id: 63,
            key: "name".into(),
            value: "Atlas".into(),
        }];
        let press = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let mut result = KeyValueResponse::default();
        for events in [
            vec![],
            vec![press(Key::Tab)],
            vec![press(Key::Tab)],
            vec![press(Key::Tab)],
            vec![press(Key::Enter)],
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| result = key_value_editor(ui, Id::unique("edit"), &mut rows),
            )
            .textures_delta
            .clear();
        }
        assert_eq!(result.event, Some(KeyValueEvent::Remove(63)));
        assert_eq!(rows[0].value, "Atlas");
    }
}
