//! Read-only, scrollable desktop tool output.
use eframe::egui::{Id, Label, RichText, ScrollArea, Ui};

/// Console line semantics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConsoleTone {
    /// Ordinary output.
    Output,
    /// Warning.
    Warning,
    /// Failure.
    Error,
}

/// A host-ordered console entry.
#[derive(Clone, Copy, Debug)]
pub struct ConsoleLine<'a> {
    /// Caller-formatted timestamp or source.
    pub source: &'a str,
    /// Message text.
    pub message: &'a str,
    /// Semantic tone.
    pub tone: ConsoleTone,
}

/// Displays wrapped, selectable output without modifying the source log.
pub fn tool_console(ui: &mut Ui, id: Id, lines: &[ConsoleLine<'_>], follow_tail: bool) {
    ScrollArea::vertical()
        .id_salt(id)
        .stick_to_bottom(follow_tail)
        .show(ui, |ui| {
            for line in lines {
                ui.label(RichText::new(line.source).small().weak());
                let (prefix, color) = match line.tone {
                    ConsoleTone::Output => ("", ui.visuals().text_color()),
                    ConsoleTone::Warning => ("Warning: ", ui.visuals().warn_fg_color),
                    ConsoleTone::Error => ("Error: ", ui.visuals().error_fg_color),
                };
                ui.add(
                    Label::new(
                        RichText::new(format!("{prefix}{}", line.message))
                            .monospace()
                            .color(color),
                    )
                    .wrap()
                    .selectable(true),
                );
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn error_is_identified_by_text_independently_of_color() {
        let entries = [ConsoleLine {
            source: "12:30",
            message: "Build failed",
            tone: ConsoleTone::Error,
        }];
        for dark in [true, false] {
            let context = Context::default();
            context.set_visuals(if dark {
                eframe::egui::Visuals::dark()
            } else {
                eframe::egui::Visuals::light()
            });
            let mut output = context.run_ui(RawInput::default(), |ui| {
                tool_console(ui, Id::unique("log"), &entries, true);
            });
            output.textures_delta.clear();
            assert!(output.shapes.iter().any(
                |s| matches!(&s.shape, Shape::Text(t) if t.galley.text() == "Error: Build failed")
            ));
        }
    }
}
