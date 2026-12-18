//! A labeled determinate progress track for compact panels.

use eframe::egui::{ProgressBar, Response, RichText, Ui};

/// Displays a task label, a numeric percentage and a slim progress bar.
///
/// Values above 100 are displayed as 100 percent. The bar is determinate
/// and has no animation or interaction. The caller supplies fresh values
/// as the task advances and owns the task's lifecycle.
pub fn progress_track(ui: &mut Ui, label: &str, percent: u8) -> Response {
    let percent = percent.min(100);
    ui.vertical(|ui| {
        let labels = ui.horizontal_wrapped(|ui| {
            let description = ui.label(RichText::new(label).strong());
            ui.label(RichText::new(format!("{percent}%")).monospace());
            description
        });
        // Use the theme's paired foreground and background, even on white panels.
        let selection = ui.visuals().selection;
        ui.visuals_mut().extreme_bg_color = selection.bg_fill;
        ui.add(
            ProgressBar::new(f32::from(percent) / 100.0)
                .fill(selection.stroke.color)
                .desired_width(ui.available_width().max(0.0))
                .desired_height(6.0)
                .corner_radius(0),
        )
        .labelled_by(labels.inner.id)
    })
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Color32, Context, Pos2, RawInput, Rect, Shape, Vec2, Visuals};

    #[test]
    fn displays_clamped_percentage_and_proportional_fill_in_each_theme() {
        let mut desktop = Visuals::light();
        desktop.extreme_bg_color = Color32::WHITE;
        desktop.selection.bg_fill = Color32::from_rgb(235, 238, 252);
        desktop.selection.stroke.color = Color32::from_rgb(80, 88, 182);
        for visuals in [Visuals::light(), Visuals::dark(), desktop] {
            let context = Context::default();
            context.set_visuals(visuals.clone());
            for (input, expected_text, fraction) in [
                (0, "0%", 0.0),
                (25, "25%", 0.25),
                (100, "100%", 1.0),
                (u8::MAX, "100%", 1.0),
            ] {
                let mut track_rect = Rect::NOTHING;
                let mut output = context.run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(144.0, 240.0))),
                        ..RawInput::default()
                    },
                    |ui| {
                        let response = progress_track(ui, "Preparing report", input);
                        assert!(!response.sense.senses_click());
                        assert!(response.rect.right() <= 144.0);
                        assert_eq!(ui.visuals(), &visuals);
                        track_rect = response.rect;
                    },
                );
                output.textures_delta.clear();
                assert!(output.shapes.iter().any(|clipped| {
                    matches!(&clipped.shape, Shape::Text(text) if text.galley.text() == expected_text)
                }));
                assert!(output.shapes.iter().any(|clipped| {
                    matches!(&clipped.shape, Shape::Rect(rect)
                        if rect.fill == visuals.selection.bg_fill
                            && rect.rect == track_rect)
                }));
                assert!(output.shapes.iter().any(|clipped| {
                    matches!(&clipped.shape, Shape::Rect(rect)
                        if rect.fill == visuals.selection.stroke.color
                            && rect.fill != visuals.selection.bg_fill
                            && rect.rect.min == track_rect.min
                            && (rect.rect.width() - track_rect.width() * fraction).abs() < 0.01)
                }));
            }
        }
    }
}
