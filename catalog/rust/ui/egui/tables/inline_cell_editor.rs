//! An inline editing session that emits explicit commit and cancellation.

use eframe::egui::{Id, Key, Modifiers, Response, TextEdit, Ui};

/// Result of an inline editing session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CellEditEvent {
    /// Commit the current draft to the host record.
    Commit(String),
    /// Cancel editing without changing the host record.
    Cancel,
}

/// Caller-owned draft for an open inline editor.
#[derive(Debug)]
pub struct CellEditorState {
    draft: String,
    focus_requested: bool,
}

impl CellEditorState {
    /// Starts editing the existing field value.
    #[must_use]
    pub fn new(value: &str) -> Self {
        Self {
            draft: value.to_owned(),
            focus_requested: true,
        }
    }

    /// Current uncommitted text.
    #[must_use]
    pub fn draft(&self) -> &str {
        &self.draft
    }
}

/// Native edit response and any completion request.
pub struct CellEditorResponse {
    /// Native text-edit response.
    pub edit: Response,
    /// Completion event, if triggered.
    pub event: Option<CellEditEvent>,
}

/// Shows a text cell editor, focusing it on the first frame.
///
/// Enter commits and Escape cancels while the editor has focus. Losing
/// focus leaves the draft intact. The host handles completion and removes
/// the editing session.
pub fn inline_cell_editor(ui: &mut Ui, id: Id, state: &mut CellEditorState) -> CellEditorResponse {
    let focused = ui.memory(|memory| memory.has_focus(id));
    let enter = focused && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Enter));
    let escape = focused && ui.input_mut(|input| input.consume_key(Modifiers::NONE, Key::Escape));
    let edit = ui.add(
        TextEdit::singleline(&mut state.draft)
            .id(id)
            .desired_width(ui.available_width()),
    );
    if state.focus_requested {
        edit.request_focus();
        state.focus_requested = false;
    }
    let event = if escape {
        Some(CellEditEvent::Cancel)
    } else if enter {
        Some(CellEditEvent::Commit(state.draft.clone()))
    } else {
        None
    };
    CellEditorResponse { edit, event }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, RawInput};

    #[test]
    fn enter_commits_edited_draft() {
        let ctx = Context::default();
        let mut state = CellEditorState::new("a");
        let mut event = None;
        for events in [
            vec![],
            vec![Event::Text("b".into())],
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| event = inline_cell_editor(ui, Id::unique("cell"), &mut state).event,
            )
            .textures_delta
            .clear();
        }
        assert_eq!(event, Some(CellEditEvent::Commit("ab".into())));
        assert_eq!(state.draft(), "ab");
    }
}
