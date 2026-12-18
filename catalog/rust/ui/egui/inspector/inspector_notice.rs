//! Compact informational and attention callouts for contextual panes.

use eframe::egui::{Frame, Label, RichText, Stroke, Ui};

/// Notice severity supplied by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeTone {
    /// General information.
    Info,
    /// A state needing attention.
    Attention,
    /// An error or failure.
    Error,
}

/// Shows a wrapping semantic notice with a distinct readable heading.
///
/// Text must describe the state independently of color.
pub fn inspector_notice(ui: &mut Ui, title: &str, detail: &str, tone: NoticeTone) {
    let visuals = ui.visuals();
    let color = match tone {
        NoticeTone::Info => visuals.hyperlink_color,
        NoticeTone::Attention => visuals.warn_fg_color,
        NoticeTone::Error => visuals.error_fg_color,
    };
    Frame::new()
        .fill(visuals.faint_bg_color)
        .stroke(Stroke::new(1.0, color))
        .inner_margin(10)
        .corner_radius(7)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(Label::new(RichText::new(title).color(color).strong()).wrap());
            ui.add(Label::new(RichText::new(detail).small()).wrap());
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape, Visuals};

    #[test]
    fn displays_notice_with_tone_border_in_both_themes() {
        for visuals in [Visuals::dark(), Visuals::light()] {
            let ctx = Context::default();
            ctx.set_visuals(visuals.clone());
            for (tone, color) in [
                (NoticeTone::Info, visuals.hyperlink_color),
                (NoticeTone::Attention, visuals.warn_fg_color),
                (NoticeTone::Error, visuals.error_fg_color),
            ] {
                let mut output = ctx.run_ui(RawInput::default(), |ui| {
                    inspector_notice(ui, "Review", "Inspect details", tone);
                });
                output.textures_delta.clear();
                assert!(output.shapes.iter().any(
                    |item| matches!(&item.shape, Shape::Rect(rect) if rect.stroke.color == color)
                ));
                assert!(output.shapes.iter().any(|item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == "Inspect details")));
            }
        }
    }
}
