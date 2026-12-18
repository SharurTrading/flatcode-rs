//! Compact sparklines with explicit missing values and finite geometry.

use eframe::egui::{Color32, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, vec2};

/// Maps finite observations to a bounded plot. Missing and non-finite
/// values produce gaps. Constant series are placed at the midpoint.
#[allow(
    clippy::cast_precision_loss,
    reason = "Plot indices become approximate logical coordinates for painting."
)]
pub(crate) fn plot_points(rect: Rect, samples: &[Option<f32>]) -> Vec<Option<Pos2>> {
    let scale = samples
        .iter()
        .flatten()
        .filter(|value| value.is_finite())
        .fold(0.0_f32, |maximum, value| maximum.max(value.abs()));
    let normalized = |value: f32| if scale == 0.0 { 0.0 } else { value / scale };
    let (min, max) = samples
        .iter()
        .flatten()
        .filter(|value| value.is_finite())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(min, max), &value| {
            let value = normalized(value);
            (min.min(value), max.max(value))
        });
    let last = samples.len().saturating_sub(1);
    samples
        .iter()
        .enumerate()
        .map(|(index, sample)| {
            let value = sample.filter(|value| value.is_finite())?;
            let x = if last == 0 {
                0.5
            } else {
                index as f32 / last as f32
            };
            let y = if min >= max {
                0.5
            } else {
                (max - normalized(value)) / (max - min)
            };
            Some(rect.lerp_inside(vec2(x, y)))
        })
        .collect()
}

/// Paints contiguous runs, keeping missing values disconnected.
pub(crate) fn paint_series(ui: &Ui, points: &[Option<Pos2>], color: Color32) {
    let mut run = Vec::new();
    for point in points.iter().chain(std::iter::once(&None)) {
        if let Some(point) = point {
            run.push(*point);
        } else {
            match run.as_slice() {
                [] => {}
                [point] => {
                    ui.painter().circle_filled(*point, 2.0, color);
                }
                _ => {
                    ui.painter().add(Shape::line(
                        std::mem::take(&mut run),
                        Stroke::new(1.8, color),
                    ));
                }
            }
            run.clear();
        }
    }
}

/// Shows a compact, width-adaptive trend line.
///
/// Supply ordered samples, with missing values represented by `None`.
/// Non-finite values are treated as gaps. The line scales to the observed
/// finite range; use a larger labelled chart when quantitative detail matters.
pub fn sparkline(ui: &mut Ui, samples: &[Option<f32>], color: Color32) -> Response {
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
    let points = plot_points(rect.shrink(4.0), samples);
    paint_series(ui, &points, color);
    response
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput};

    #[test]
    fn plots_finite_samples_inside_bounds_and_breaks_paths_at_missing_values() {
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(100.0, 30.0));
        let samples = [
            Some(-f32::MAX),
            Some(0.0),
            None,
            Some(f32::MAX),
            Some(f32::NAN),
        ];
        let points = plot_points(rect, &samples);
        assert_eq!(points[2], None);
        assert_eq!(points[4], None);
        assert!(points.iter().flatten().all(|point| rect.contains(*point)));
        assert_eq!(plot_points(rect, &[Some(3.0)]), [Some(rect.center())]);
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            sparkline(ui, &samples, Color32::GREEN);
        });
        output.textures_delta.clear();
        assert!(
            output
                .shapes
                .iter()
                .any(|shape| matches!(&shape.shape, Shape::Path(path) if path.points.len() == 2))
        );
    }
}
