//! A larger labelled trend chart with hover inspection of finite observations.

use eframe::egui::{Label, RichText, Sense, Stroke, Ui, vec2};

use crate::sparkline::{paint_series, plot_points};

/// Host-formatted series labels and observations.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrendView<'a> {
    /// Series heading including units if necessary.
    pub title: &'a str,
    /// First horizontal-axis label.
    pub start: &'a str,
    /// Last horizontal-axis label.
    pub end: &'a str,
    /// Ordered observations; `None` represents a gap.
    pub values: &'a [Option<f32>],
}

/// Displays a trend plot and returns the nearest hovered observation index.
///
/// Non-finite observations are treated as missing. The host can use the
/// returned index to display exact units or accompanying record details.
pub fn trend_chart(ui: &mut Ui, view: TrendView<'_>) -> Option<usize> {
    ui.label(RichText::new(view.title).strong());
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), 150.0), Sense::hover());
    let plot = rect.shrink(8.0);
    let stroke = Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color);
    for y in [0.0, 0.5, 1.0] {
        ui.painter().line_segment(
            [
                plot.lerp_inside(vec2(0.0, y)),
                plot.lerp_inside(vec2(1.0, y)),
            ],
            stroke,
        );
    }
    let points = plot_points(plot, view.values);
    let color = ui.visuals().hyperlink_color;
    paint_series(ui, &points, color);
    let hovered = response.hover_pos().and_then(|position| {
        points
            .iter()
            .enumerate()
            .filter_map(|(index, point)| point.map(|point| (index, point)))
            .min_by(|(_, a), (_, b)| {
                (a.x - position.x)
                    .abs()
                    .total_cmp(&(b.x - position.x).abs())
            })
    });
    if let Some((index, point)) = hovered {
        ui.painter().line_segment(
            [
                eframe::egui::pos2(point.x, plot.top()),
                eframe::egui::pos2(point.x, plot.bottom()),
            ],
            stroke,
        );
        ui.painter().circle_filled(point, 4.0, color);
        if let Some(Some(value)) = view.values.get(index) {
            response.on_hover_text(format!("Observation {}: {value}", index.saturating_add(1)));
        }
    }
    ui.horizontal(|ui| {
        ui.add(Label::new(RichText::new(view.start).small().weak()).truncate());
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                ui.add(Label::new(RichText::new(view.end).small().weak()).truncate());
            },
        );
    });
    hovered.map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Pos2, RawInput, Rect, Shape};

    #[test]
    fn hovering_over_sample_selects_and_highlights_it() {
        let ctx = Context::default();
        let view = TrendView {
            title: "Visits",
            start: "Mon",
            end: "Fri",
            values: &[Some(1.0), None, Some(3.0)],
        };
        let rect = Rect::from_min_size(Pos2::ZERO, vec2(300.0, 260.0));
        let mut selected = None;
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(rect),
                ..Default::default()
            },
            |ui| selected = trend_chart(ui, view),
        );
        output.textures_delta.clear();
        assert_eq!(selected, None);
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(rect),
                events: vec![Event::PointerMoved(eframe::egui::pos2(270.0, 80.0))],
                ..Default::default()
            },
            |ui| selected = trend_chart(ui, view),
        );
        output.textures_delta.clear();
        assert_eq!(selected, Some(2));
        assert!(
            output
                .shapes
                .iter()
                .any(|item| matches!(&item.shape, Shape::Circle(circle) if (circle.radius - 4.0).abs() < f32::EPSILON))
        );
    }
}
