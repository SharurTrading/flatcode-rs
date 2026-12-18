//! A chronological activity presentation for contextual workspace history.

use eframe::egui::{Label, RichText, Sense, Ui, vec2};

/// A read-only activity entry. The caller supplies entries in display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivityEntry<'a> {
    /// Visible time or sequence label.
    pub time: &'a str,
    /// Short event heading.
    pub title: &'a str,
    /// Optional event description.
    pub detail: &'a str,
    /// Whether to emphasize this entry.
    pub highlighted: bool,
}

/// Shows a chronological timeline whose entries wrap within the current pane.
///
/// The caller determines ordering and time formatting. Highlighting is a
/// complementary cue for the newest or otherwise relevant entry.
pub fn activity_timeline(ui: &mut Ui, entries: &[ActivityEntry<'_>]) {
    for entry in entries {
        ui.horizontal_top(|ui| {
            let (rect, _) = ui.allocate_exact_size(vec2(12.0, 18.0), Sense::hover());
            let color = if entry.highlighted {
                ui.visuals().hyperlink_color
            } else {
                ui.visuals().weak_text_color()
            };
            ui.painter().circle_filled(rect.center(), 3.5, color);
            ui.vertical(|ui| {
                ui.label(RichText::new(entry.time).small().weak());
                ui.add(Label::new(RichText::new(entry.title).strong()).wrap());
                if !entry.detail.is_empty() {
                    ui.add(Label::new(RichText::new(entry.detail).small().weak()).wrap());
                }
            });
        });
        ui.add_space(6.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, Context, RawInput, Shape};

    #[test]
    fn renders_entries_and_highlighted_indicator() {
        let entries = [
            ActivityEntry {
                time: "09:24",
                title: "Updated",
                detail: "Context changed",
                highlighted: true,
            },
            ActivityEntry {
                time: "08:10",
                title: "Created",
                detail: "",
                highlighted: false,
            },
        ];
        let ctx = Context::default();
        let mut color = Color32::TRANSPARENT;
        let mut output = ctx.run_ui(RawInput::default(), |ui| {
            color = ui.visuals().hyperlink_color;
            activity_timeline(ui, &entries);
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|item| matches!(&item.shape, Shape::Circle(circle) if circle.fill == color))
        );
        for label in ["Updated", "Created", "Context changed"] {
            assert!(output.shapes.iter().any(
                |item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == label)
            ));
        }
    }
}
