//! Theme-aware textual patch review with meaningful line markers.
use eframe::egui::{Label, RichText, Ui};
/// An aligned line's change and numbering.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineChange {
    /// Preserved source line.
    Context {
        /// Original line number.
        old: usize,
        /// Proposed line number.
        new: usize,
    },
    /// Inserted line.
    Added {
        /// Proposed line number.
        new: usize,
    },
    /// Deleted line.
    Removed {
        /// Original line number.
        old: usize,
    },
}
/// Caller-aligned diff row.
#[derive(Clone, Copy, Debug)]
pub struct ReviewLine<'a> {
    /// Operation and line numbering.
    pub change: LineChange,
    /// Line contents without a terminator.
    pub text: &'a str,
}
/// Displays ordered line changes with independent text markers.
pub fn line_review(ui: &mut Ui, lines: &[ReviewLine<'_>]) {
    for line in lines {
        let (gutter, color) = match line.change {
            LineChange::Context { old, new } => {
                (format!("{old:>4} {new:>4}  "), ui.visuals().text_color())
            }
            LineChange::Added { new } => (format!("     {new:>4} +"), ui.visuals().hyperlink_color),
            LineChange::Removed { old } => {
                (format!("{old:>4}      −"), ui.visuals().error_fg_color)
            }
        };
        ui.horizontal_top(|ui| {
            ui.label(RichText::new(gutter).monospace().color(color));
            ui.add(
                Label::new(RichText::new(line.text).monospace())
                    .selectable(true)
                    .wrap(),
            );
        });
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};
    #[test]
    fn additions_and_removals_have_distinct_textual_gutters() {
        let rows = [
            ReviewLine {
                change: LineChange::Removed { old: 3 },
                text: "old",
            },
            ReviewLine {
                change: LineChange::Added { new: 3 },
                text: "new",
            },
        ];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            line_review(ui, &rows);
        });
        output.textures_delta.clear();
        for marker in ["   3      −", "        3 +"] {
            assert!(output.shapes.iter().any(
                |shape| matches!(&shape.shape, Shape::Text(text) if text.galley.text() == marker)
            ));
        }
    }
}
