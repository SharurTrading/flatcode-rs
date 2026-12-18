//! Labelled horizontal comparison bars for nonnegative measurements.

use eframe::egui::{Align, Label, Layout, RichText, Sense, Ui, vec2};

/// One measurement in a comparison chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarDatum<'a> {
    /// Measurement label.
    pub label: &'a str,
    /// Nonnegative finite magnitude.
    pub magnitude: f32,
    /// Formatted value including units.
    pub display: &'a str,
}

/// Displays comparison bars scaled to the largest valid measurement.
///
/// Invalid measurements are visibly marked unavailable and omitted from
/// scaling. Zero measurements remain visible through their labels.
pub fn horizontal_bars(ui: &mut Ui, bars: &[BarDatum<'_>]) {
    let max = bars
        .iter()
        .filter(|bar| bar.magnitude.is_finite() && bar.magnitude >= 0.0)
        .fold(0.0_f32, |max, bar| max.max(bar.magnitude));
    for bar in bars {
        let valid = bar.magnitude.is_finite() && bar.magnitude >= 0.0;
        ui.horizontal(|ui| {
            ui.add(Label::new(bar.label).truncate());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(
                    Label::new(
                        RichText::new(if valid { bar.display } else { "Unavailable" })
                            .small()
                            .weak(),
                    )
                    .truncate(),
                );
            });
        });
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, 3.0, ui.visuals().faint_bg_color);
        if valid && max > 0.0 {
            let end = rect.lerp_inside(vec2(bar.magnitude / max, 1.0));
            let fill = eframe::egui::Rect::from_min_max(rect.min, end);
            ui.painter()
                .rect_filled(fill, 3.0, ui.visuals().hyperlink_color);
        }
        ui.add_space(6.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};

    #[test]
    fn valid_magnitudes_render_proportional_widths_and_nan_is_unavailable() {
        let bars = [
            BarDatum {
                label: "A",
                magnitude: 10.0,
                display: "10",
            },
            BarDatum {
                label: "B",
                magnitude: 5.0,
                display: "5",
            },
            BarDatum {
                label: "C",
                magnitude: f32::NAN,
                display: "invalid",
            },
        ];
        let mut accent = eframe::egui::Color32::TRANSPARENT;
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            accent = ui.visuals().hyperlink_color;
            horizontal_bars(ui, &bars);
        });
        output.textures_delta.clear();
        let widths: Vec<_> = output
            .shapes
            .iter()
            .filter_map(|item| match &item.shape {
                Shape::Rect(rect) if rect.fill == accent => Some(rect.rect.width()),
                _ => None,
            })
            .collect();
        assert_eq!(widths.len(), 2);
        assert!((widths[0] * 0.5 - widths[1]).abs() < 0.01);
        assert!(output.shapes.iter().any(
            |item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == "Unavailable")
        ));
    }
}
