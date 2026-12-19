//! Searchable tool output with an explicit follow-tail preference.
use crate::tool_console::{ConsoleLine, ConsoleTone, tool_console};
use eframe::egui::{Id, RichText, TextEdit, Ui};
/// Local log filter settings.
#[derive(Debug)]
pub struct FilteredConsole {
    /// Search query.
    pub query: String,
    /// Include only warning and error entries.
    pub attention_only: bool,
    /// Follow newly appended entries when at the bottom.
    pub follow_tail: bool,
}
impl Default for FilteredConsole {
    fn default() -> Self {
        Self {
            query: String::new(),
            attention_only: false,
            follow_tail: true,
        }
    }
}
impl FilteredConsole {
    /// Displays filtered entries in original log order.
    pub fn show(&mut self, ui: &mut Ui, id: Id, entries: &[ConsoleLine<'_>]) {
        ui.add(
            TextEdit::singleline(&mut self.query)
                .hint_text("Filter output")
                .desired_width(f32::INFINITY),
        );
        ui.horizontal_wrapped(|ui| {
            ui.checkbox(&mut self.attention_only, "Warnings and errors");
            ui.checkbox(&mut self.follow_tail, "Follow output");
        });
        let query = self.query.to_lowercase();
        let matches: Vec<_> = entries
            .iter()
            .copied()
            .filter(|entry| {
                (!self.attention_only || entry.tone != ConsoleTone::Output)
                    && query.split_whitespace().all(|word| {
                        entry.source.to_lowercase().contains(word)
                            || entry.message.to_lowercase().contains(word)
                    })
            })
            .collect();
        if matches.is_empty() {
            ui.label(RichText::new("No matching output").weak());
        }
        tool_console(ui, id, &matches, self.follow_tail);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn attention_filter_conjoins_with_text_query() {
        let log = [
            ConsoleLine {
                source: "Build",
                message: "Working",
                tone: ConsoleTone::Output,
            },
            ConsoleLine {
                source: "Build",
                message: "Missing dependency",
                tone: ConsoleTone::Error,
            },
            ConsoleLine {
                source: "Test",
                message: "Failed",
                tone: ConsoleTone::Error,
            },
        ];
        let mut state = FilteredConsole {
            query: "build".into(),
            attention_only: true,
            follow_tail: false,
        };
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            state.show(ui, Id::unique("console"), &log);
        });
        output.textures_delta.clear();
        let has = |label| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()==label))
        };
        assert!(has("Error: Missing dependency"));
        assert!(!has("Working"));
        assert!(!has("Error: Failed"));
    }
}
