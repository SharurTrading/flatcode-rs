//! Read-only numbered source text with a focused line.
use eframe::egui::{Frame, Id, Label, RichText, ScrollArea, Ui};
/// Shows all source lines including empty final lines.
///
/// The supplied line number is one-based. Out-of-range values highlight nothing.
pub fn source_listing(ui: &mut Ui, id: Id, source: &str, highlighted: Option<usize>) {
    ScrollArea::both().id_salt(id).show(ui, |ui| {
        for (index, line) in source.split('\n').enumerate() {
            let number = index.saturating_add(1);
            let selected = highlighted == Some(number);
            let fill = if selected {
                ui.visuals().selection.bg_fill
            } else {
                eframe::egui::Color32::TRANSPARENT
            };
            Frame::new().fill(fill).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{number:>5}")).monospace().weak());
                    ui.add(
                        Label::new(RichText::new(line).monospace())
                            .selectable(true)
                            .extend(),
                    );
                });
            });
        }
    });
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn final_empty_line_keeps_its_number() {
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            source_listing(ui, Id::unique("file"), "first\nsecond\n", Some(2));
        });
        output.textures_delta.clear();
        for label in ["    1", "    2", "    3", "second"] {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == label))
            );
        }
    }
}
