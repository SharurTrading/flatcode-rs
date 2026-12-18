//! Labelled multiline text editing with a Unicode character count.

use eframe::egui::{Id, Response, RichText, TextEdit, Ui};

/// Response from a text area.
pub struct TextAreaResponse {
    /// Native multiline edit.
    pub edit: Response,
    /// Number of Unicode scalar values currently in the text.
    pub characters: usize,
    /// Whether the host-supplied maximum has been exceeded.
    pub over_limit: bool,
}

/// Shows a wrapping multiline editor with a visible character limit.
///
/// The limit is advisory to the editor; over-limit text is preserved and
/// reported so the host can reject submission without losing pasted content.
pub fn text_area(
    ui: &mut Ui,
    id: Id,
    label: &str,
    value: &mut String,
    max_characters: usize,
) -> TextAreaResponse {
    let label = ui.label(RichText::new(label).strong());
    let edit = ui
        .add(
            TextEdit::multiline(value)
                .id(id)
                .desired_rows(4)
                .desired_width(ui.available_width()),
        )
        .labelled_by(label.id);
    let characters = value.chars().count();
    let over_limit = characters > max_characters;
    let count = RichText::new(format!("{characters} / {max_characters} characters")).small();
    ui.label(if over_limit {
        count.color(ui.visuals().error_fg_color)
    } else {
        count.weak()
    });
    TextAreaResponse {
        edit,
        characters,
        over_limit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, RawInput};

    #[test]
    fn counts_unicode_characters_and_reports_limit_without_truncation() {
        let ctx = Context::default();
        let mut value = String::from("é");
        for (events, count) in [(vec![], 1), (vec![Event::Text("🙂界".into())], 3)] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| {
                    let response =
                        text_area(ui, Id::unique("description"), "Description", &mut value, 2);
                    response.edit.request_focus();
                    assert_eq!(response.characters, count);
                    assert_eq!(response.over_limit, count > 2);
                },
            )
            .textures_delta
            .clear();
        }
        assert_eq!(value, "é🙂界");
    }
}
