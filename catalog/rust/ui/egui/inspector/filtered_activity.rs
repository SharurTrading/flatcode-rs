//! Text search within an ordered activity timeline.
use crate::activity_timeline::{ActivityEntry, activity_timeline};
use eframe::egui::{RichText, TextEdit, Ui};
/// Retained activity query.
#[derive(Default, Debug)]
pub struct FilteredActivity {
    /// Query applied to time, title and description.
    pub query: String,
}
impl FilteredActivity {
    /// Displays matching activity in host order.
    pub fn show(&mut self, ui: &mut Ui, entries: &[ActivityEntry<'_>]) {
        ui.add(
            TextEdit::singleline(&mut self.query)
                .hint_text("Search activity")
                .desired_width(f32::INFINITY),
        );
        let query = self.query.to_lowercase();
        let matches: Vec<_> = entries
            .iter()
            .copied()
            .filter(|entry| {
                query.split_whitespace().all(|word| {
                    [entry.time, entry.title, entry.detail]
                        .iter()
                        .any(|value| value.to_lowercase().contains(word))
                })
            })
            .collect();
        if matches.is_empty() {
            ui.label(RichText::new("No matching activity").weak());
        }
        activity_timeline(ui, &matches);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn search_terms_match_multiple_fields_and_preserve_entry_detail() {
        let entries = [
            ActivityEntry {
                time: "09:30",
                title: "Edited",
                detail: "Readme",
                highlighted: true,
            },
            ActivityEntry {
                time: "09:31",
                title: "Edited",
                detail: "Source",
                highlighted: false,
            },
        ];
        let mut state = FilteredActivity {
            query: "edited readme".into(),
        };
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            state.show(ui, &entries);
        });
        output.textures_delta.clear();
        let rendered = |label| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()==label))
        };
        assert!(rendered("Readme"));
        assert!(rendered("09:30"));
        assert!(!rendered("Source"));
    }
}
