//! Interactive preview of literal replacement changes.
use crate::literal_replace::literal_replace;
use eframe::egui::{Button, Label, RichText, ScrollArea, TextEdit, Ui};

/// Search and replacement input fields.
#[derive(Default, Debug)]
pub struct ReplacePreviewPanel {
    /// Literal query.
    pub needle: String,
    /// Replacement text.
    pub replacement: String,
}

impl ReplacePreviewPanel {
    /// Shows the candidate text and returns it only when the enabled apply action is clicked.
    pub fn show(&mut self, ui: &mut Ui, text: &str) -> Option<String> {
        ui.add(
            TextEdit::singleline(&mut self.needle)
                .hint_text("Find literal text")
                .desired_width(f32::INFINITY),
        );
        ui.add(
            TextEdit::singleline(&mut self.replacement)
                .hint_text("Replace with")
                .desired_width(f32::INFINITY),
        );
        let preview = literal_replace(text, &self.needle, &self.replacement);
        if let Some(preview) = preview {
            let count = preview.count;
            ui.label(RichText::new(format!("{count} matches")).weak());
            if ui
                .add_enabled(
                    count > 0 && preview.text != text,
                    Button::new("Apply replacements"),
                )
                .clicked()
            {
                return Some(preview.text);
            }
            ScrollArea::vertical().show(ui, |ui| {
                ui.add(
                    Label::new(RichText::new(&preview.text).monospace())
                        .selectable(true)
                        .wrap(),
                );
            });
        } else {
            ui.label(RichText::new("Enter text to find").weak());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn displays_candidate_and_count_without_mutating_source() {
        let mut panel = ReplacePreviewPanel {
            needle: "cat".into(),
            replacement: "dog".into(),
        };
        let source = "cat cat";
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(panel.show(ui, source), None);
        });
        output.textures_delta.clear();
        for label in ["2 matches", "dog dog"] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            );
        }
        assert_eq!(source, "cat cat");
    }
}
