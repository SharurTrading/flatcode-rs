//! A compact progress ring with a readable status label and explicit validation.

use eframe::egui::{Align2, FontId, Response, Sense, Shape, Stroke, Ui, vec2};

/// The supplied progress fraction is non-finite or outside zero through one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidProgress;

/// Displays a progress ring and a caller-defined label.
///
/// The numerical
/// fraction is also rendered as text, so progress is not communicated by
/// color or arc length alone.
///
/// # Errors
/// Returns `InvalidProgress` for a non-finite or out-of-range fraction.
pub fn progress_ring(ui: &mut Ui, fraction: f32, label: &str) -> Result<Response, InvalidProgress> {
    if !fraction.is_finite() || !(0.0..=1.0).contains(&fraction) {
        ui.label("Invalid progress");
        return Err(InvalidProgress);
    }
    let (rect, response) = ui.allocate_exact_size(vec2(76.0, 76.0), Sense::hover());
    let center = rect.center();
    let radius = 31.0;
    ui.painter().circle_stroke(
        center,
        radius,
        Stroke::new(5.0, ui.visuals().faint_bg_color),
    );
    if fraction > 0.0 {
        let points: Vec<_> = (0..=64_u16)
            .map(|index| {
                let angle = std::f32::consts::TAU * fraction * f32::from(index) / 64.0
                    - std::f32::consts::FRAC_PI_2;
                eframe::egui::pos2(
                    angle.cos().mul_add(radius, center.x),
                    angle.sin().mul_add(radius, center.y),
                )
            })
            .collect();
        ui.painter().add(Shape::line(
            points,
            Stroke::new(5.0, ui.visuals().hyperlink_color),
        ));
    }
    ui.painter().text(
        center,
        Align2::CENTER_CENTER,
        format!("{:.0}%", fraction * 100.0),
        FontId::proportional(18.0),
        ui.visuals().text_color(),
    );
    ui.label(label);
    Ok(response.on_hover_text(label))
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn validates_fraction_and_draws_arc_only_for_positive_valid_progress() {
        for fraction in [0.0, 0.5, 1.0, f32::INFINITY, -1.0] {
            let mut valid = false;
            let mut output = Context::default().run_ui(RawInput::default(), |ui| {
                valid = progress_ring(ui, fraction, "Progress").is_ok();
            });
            output.textures_delta.clear();
            assert_eq!(valid, (0.0..=1.0).contains(&fraction));
            let arc = output
                .shapes
                .iter()
                .any(|item| matches!(&item.shape, Shape::Path(path) if path.points.len() == 65));
            assert_eq!(arc, fraction > 0.0 && fraction <= 1.0);
        }
    }
}
