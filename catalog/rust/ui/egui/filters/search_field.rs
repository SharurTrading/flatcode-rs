//! A labeled single-line search input with an explicit clear action.

use eframe::egui::{Button, Id, Response, RichText, TextEdit, Ui};

/// Responses from the field and its clear button.
pub struct SearchFieldResponse {
    /// Text input response, marked changed on either editing or clearing.
    pub edit: Response,
    /// Clear action response; the button is disabled while the query is empty.
    pub clear: Response,
}

/// Edits a caller-owned query and restores input focus after clearing it.
///
/// Give each field a stable, unique `id` and a descriptive `label`.
/// This component only edits text. Filtering, submission and debouncing belong
/// to the caller.
pub fn search_field(ui: &mut Ui, id: Id, label: &str, query: &mut String) -> SearchFieldResponse {
    ui.push_id(id, |ui| {
        ui.vertical(|ui| {
            let (label, clear) = ui
                .horizontal_wrapped(|ui| {
                    let label = ui.label(RichText::new(label).strong());
                    let clear =
                        ui.add_enabled(!query.is_empty(), Button::new("Clear search").small());
                    (label, clear)
                })
                .inner;
            if clear.clicked() {
                query.clear();
            }
            let mut edit = ui
                .add(
                    TextEdit::singleline(query)
                        .id(id)
                        .hint_text("Type to filter")
                        .desired_width(f32::INFINITY),
                )
                .labelled_by(label.id);
            if clear.clicked() {
                edit.mark_changed();
                edit.request_focus();
            }
            SearchFieldResponse { edit, clear }
        })
        .inner
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Vec2};

    fn frame(
        context: &Context,
        id: Id,
        query: &mut String,
        events: Vec<Event>,
    ) -> SearchFieldResponse {
        let mut response = None;
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(156.0, 240.0))),
                events,
                ..RawInput::default()
            },
            |ui| {
                response = Some(search_field(ui, id, "Find records", query));
            },
        );
        output.textures_delta.clear();
        response.expect("rendered search field")
    }

    #[test]
    fn editing_unicode_and_clearing_query_report_changes_and_restore_focus() {
        let context = Context::default();
        let id = Id::unique("record-query");
        let mut query = String::new();
        let response = frame(&context, id, &mut query, Vec::new());
        assert!(!response.edit.changed());
        assert!(!response.clear.enabled());

        response.edit.request_focus();
        let response = frame(&context, id, &mut query, vec![Event::Text("café".into())]);
        assert_eq!(query, "café");
        assert!(response.edit.changed());
        let response = frame(&context, id, &mut query, Vec::new());
        assert!(response.clear.enabled());
        assert!(!response.edit.changed());

        response.clear.request_focus();
        let response = frame(
            &context,
            id,
            &mut query,
            vec![Event::Key {
                key: Key::Enter,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(response.clear.clicked());
        assert!(response.edit.changed());
        assert!(response.edit.has_focus());
        assert_eq!(query, "");
        let response = frame(&context, id, &mut query, Vec::new());
        assert!(!response.clear.enabled());
        assert!(!response.edit.changed());
    }
}
