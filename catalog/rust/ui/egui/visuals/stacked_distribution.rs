//! A quantitative stacked distribution with a visible labelled legend.

use eframe::egui::{Color32, Rect, RichText, Sense, Ui, vec2};

/// A distribution component with an explicit display label.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DistributionPart<'a> {
    /// Component name.
    pub label: &'a str,
    /// Finite nonnegative weight.
    pub weight: f32,
    /// Caller-formatted value.
    pub value: &'a str,
    /// Segment and legend color.
    pub color: Color32,
}

/// Reasons the display cannot form a distribution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DistributionError {
    /// At least one weight is negative or non-finite.
    InvalidWeight,
    /// All supplied weights are zero or the list is empty.
    Empty,
}

/// Shows a proportional stacked bar and a labelled legend.
///
/// Rejects invalid weights without silently substituting values. Values are
/// normalized against the largest weight before summation to avoid overflow
/// even when individual finite weights are large.
///
/// # Errors
/// Returns `DistributionError` for invalid weights or an empty distribution.
pub fn stacked_distribution(
    ui: &mut Ui,
    parts: &[DistributionPart<'_>],
) -> Result<(), DistributionError> {
    if parts
        .iter()
        .any(|part| !part.weight.is_finite() || part.weight < 0.0)
    {
        ui.label("Invalid distribution data");
        return Err(DistributionError::InvalidWeight);
    }
    let max = parts.iter().fold(0.0_f32, |max, part| max.max(part.weight));
    if max == 0.0 {
        ui.label("No distribution data");
        return Err(DistributionError::Empty);
    }
    let total: f32 = parts.iter().map(|part| part.weight / max).sum();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 16.0), Sense::hover());
    let mut start = 0.0_f32;
    for part in parts {
        let end = (start + (part.weight / max) / total).min(1.0);
        if end > start {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    rect.lerp_inside(vec2(start, 0.0)),
                    rect.lerp_inside(vec2(end, 1.0)),
                ),
                0.0,
                part.color,
            );
        }
        start = end;
    }
    ui.horizontal_wrapped(|ui| {
        for part in parts {
            let (rect, _) = ui.allocate_exact_size(vec2(8.0, 12.0), Sense::hover());
            ui.painter().circle_filled(rect.center(), 3.5, part.color);
            ui.label(RichText::new(format!("{} {}", part.label, part.value)).small());
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};

    #[test]
    fn rejects_invalid_distribution_and_renders_equal_weights() {
        let parts = [
            DistributionPart {
                label: "A",
                weight: f32::MAX,
                value: "50%",
                color: Color32::RED,
            },
            DistributionPart {
                label: "B",
                weight: f32::MAX,
                value: "50%",
                color: Color32::BLUE,
            },
        ];
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            assert_eq!(stacked_distribution(ui, &[]), Err(DistributionError::Empty));
            assert_eq!(
                stacked_distribution(
                    ui,
                    &[DistributionPart {
                        weight: f32::NAN,
                        ..parts[0]
                    }]
                ),
                Err(DistributionError::InvalidWeight)
            );
            assert_eq!(stacked_distribution(ui, &parts), Ok(()));
        });
        output.textures_delta.clear();
        let rectangles: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|item| match &item.shape {
                Shape::Rect(rect) if [Color32::RED, Color32::BLUE].contains(&rect.fill) => {
                    Some(rect.rect)
                }
                _ => None,
            })
            .collect();
        assert_eq!(rectangles.len(), 2);
        assert!((rectangles[0].width() - rectangles[1].width()).abs() < 0.01);
        assert!((rectangles[0].right() - rectangles[1].left()).abs() < 0.01);
    }
}
