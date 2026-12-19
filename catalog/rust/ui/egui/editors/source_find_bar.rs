//! In-document literal search navigation.
use crate::match_cursor::MatchCursor;
use eframe::egui::{Button, RichText, TextEdit, Ui};
use std::ops::Range;
/// Caller-owned find bar state retaining the active match on unchanged text.
#[derive(Debug, Default)]
pub struct SourceFindBar {
    query: String,
    source: String,
    cursor: MatchCursor,
}
impl SourceFindBar {
    /// Changes the query and invalidates the previous search.
    pub fn set_query(&mut self, query: String) {
        self.query = query;
        self.cursor.reset(&self.source, &self.query);
    }
    /// Displays the find controls and returns the active byte range.
    pub fn show(&mut self, ui: &mut Ui, text: &str) -> Option<Range<usize>> {
        let edited = ui
            .add(
                TextEdit::singleline(&mut self.query)
                    .hint_text("Find in document")
                    .desired_width(f32::INFINITY),
            )
            .changed();
        if edited || self.source != text {
            self.source.clear();
            self.source.push_str(text);
            self.cursor.reset(text, &self.query);
        }
        ui.horizontal(|ui| {
            if ui
                .add_enabled(self.cursor.count() > 0, Button::new("Previous"))
                .clicked()
            {
                self.cursor.previous_match();
            }
            if ui
                .add_enabled(self.cursor.count() > 0, Button::new("Next"))
                .clicked()
            {
                self.cursor.next_match();
            }
            let total = self.cursor.count();
            let index = self
                .cursor
                .current()
                .map_or(0, |(index, _)| index.saturating_add(1));
            ui.label(RichText::new(format!("{index} / {total}")).small().weak());
        });
        self.cursor.current().map(|(_, range)| range.clone())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn document_replacement_recomputes_ranges_and_visible_match_count() {
        let context = Context::default();
        let mut bar = SourceFindBar::default();
        bar.set_query("x".into());
        for (source, range, label) in [
            ("xx", Some(0..1), "1 / 2"),
            ("éx", Some(2..3), "1 / 1"),
            ("abc", None, "0 / 0"),
        ] {
            let mut output = context.run_ui(RawInput::default(), |ui| {
                assert_eq!(bar.show(ui, source), range);
            });
            output.textures_delta.clear();
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            );
        }
    }
}
