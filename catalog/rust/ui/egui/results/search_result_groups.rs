//! Search results grouped by source item.
use eframe::egui::{Button, Label, RichText, Ui, vec2};
/// A result with host-formatted excerpt.
#[derive(Clone, Copy, Debug)]
pub struct GroupedMatch<'a> {
    /// Unique match identity.
    pub id: u64,
    /// Visible source location such as line number.
    pub location: &'a str,
    /// Match excerpt.
    pub excerpt: &'a str,
}
/// One source group in ranked display order.
#[derive(Clone, Copy, Debug)]
pub struct SearchResultGroup<'a> {
    /// Source item label.
    pub source: &'a str,
    /// Matches in display order.
    pub matches: &'a [GroupedMatch<'a>],
}
/// Renders nonempty groups and returns one activation request.
pub fn search_result_groups(ui: &mut Ui, groups: &[SearchResultGroup<'_>]) -> Option<u64> {
    let mut chosen = None;
    for group in groups.iter().filter(|group| !group.matches.is_empty()) {
        ui.label(RichText::new(group.source).strong());
        for entry in group.matches {
            ui.push_id(entry.id, |ui| {
                if ui
                    .add(Button::new(entry.location).min_size(vec2(ui.available_width(), 25.0)))
                    .clicked()
                {
                    chosen = Some(entry.id);
                }
                ui.add(
                    Label::new(RichText::new(entry.excerpt).monospace())
                        .wrap()
                        .selectable(true),
                );
            });
        }
        ui.separator();
    }
    chosen
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn only_nonempty_groups_render_source_and_match_excerpt() {
        let matches = [GroupedMatch {
            id: 9,
            location: "Line 42",
            excerpt: "let item = value;",
        }];
        let groups = [
            SearchResultGroup {
                source: "old.rs",
                matches: &[],
            },
            SearchResultGroup {
                source: "main.rs",
                matches: &matches,
            },
        ];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(search_result_groups(ui, &groups), None);
        });
        output.textures_delta.clear();
        let has = |label| {
            output
                .shapes
                .iter()
                .any(|s| matches!(&s.shape,Shape::Text(t) if t.galley.text()==label))
        };
        assert!(has("main.rs"));
        assert!(has("Line 42"));
        assert!(has("let item = value;"));
        assert!(!has("old.rs"));
    }
}
