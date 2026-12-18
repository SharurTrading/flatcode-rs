//! A compact status label with a semantic color indicator.

use eframe::egui::{Color32, Frame, Margin, Response, RichText, Sense, Ui, Vec2, Visuals};

/// Semantic tone used for the badge's indicator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusTone {
    /// Neutral or inactive state.
    Neutral,
    /// Informational or active state.
    Info,
    /// Successful state.
    Success,
    /// State requiring attention.
    Warning,
    /// Error or failed state.
    Error,
}

fn indicator_color(visuals: &Visuals, tone: StatusTone) -> Color32 {
    match tone {
        StatusTone::Neutral => visuals.weak_text_color(),
        StatusTone::Info => visuals.hyperlink_color,
        StatusTone::Success => {
            if visuals.dark_mode {
                Color32::from_rgb(113, 206, 157)
            } else {
                Color32::from_rgb(35, 111, 81)
            }
        }
        StatusTone::Warning => visuals.warn_fg_color,
        StatusTone::Error => visuals.error_fg_color,
    }
}

/// Displays a non-interactive status badge.
///
/// Supply a label that communicates the actual state in words because the
/// colored indicator is only supplementary. Long labels can wrap. The
/// response identifies the badge's frame for optional caller tooltips.
pub fn status_badge(ui: &mut Ui, label: &str, tone: StatusTone) -> Response {
    let visuals = ui.visuals();
    let color = indicator_color(visuals, tone);
    Frame::new()
        .fill(visuals.faint_bg_color)
        .stroke(visuals.widgets.noninteractive.bg_stroke)
        .corner_radius(8)
        .inner_margin(Margin::symmetric(7, 3))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let (rect, _) = ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                ui.painter().circle_filled(rect.center(), 3.5, color);
                ui.label(RichText::new(label).strong());
            });
        })
        .response
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Pos2, RawInput, Rect, Shape};

    #[test]
    fn displays_matching_status_text_and_indicator_in_each_theme() {
        for visuals in [Visuals::light(), Visuals::dark()] {
            let context = Context::default();
            context.set_visuals(visuals.clone());
            for (tone, label) in [
                (StatusTone::Neutral, "Pending"),
                (StatusTone::Info, "Processing"),
                (StatusTone::Success, "Complete"),
                (StatusTone::Warning, "Review required"),
                (StatusTone::Error, "Failed"),
            ] {
                let mut output = context.run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(160.0, 240.0))),
                        ..RawInput::default()
                    },
                    |ui| {
                        let response = status_badge(ui, label, tone);
                        assert!(!response.sense.senses_click());
                        assert!(response.rect.right() <= 160.0);
                        assert_eq!(ui.visuals(), &visuals);
                    },
                );
                output.textures_delta.clear();
                assert!(output.shapes.iter().any(|clipped| {
                    matches!(&clipped.shape, Shape::Text(text) if text.galley.text() == label)
                }));
                assert!(output.shapes.iter().any(|clipped| {
                    matches!(&clipped.shape, Shape::Circle(circle) if circle.fill == indicator_color(&visuals, tone))
                }));
            }
        }
    }
}
