//! Compact dashboard metrics with optional sparklines and semantic change labels.

use eframe::egui::{Frame, Label, RichText, Stroke, Ui};

use crate::sparkline::sparkline;
use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};

/// Meaning of a metric's change, supplied by the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetricTone {
    /// Neutral change or informational context.
    Neutral,
    /// A positive outcome.
    Positive,
    /// A change requiring attention.
    Attention,
}

/// Display data for a dashboard metric.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MetricView<'a> {
    /// Descriptive metric label.
    pub label: &'a str,
    /// Formatted primary value, including units where appropriate.
    pub value: &'a str,
    /// Change or comparison label.
    pub change: &'a str,
    /// Meaning of that change.
    pub tone: MetricTone,
    /// Optional ordered samples.
    pub samples: &'a [Option<f32>],
}

/// Renders a theme-aware metric tile.
///
/// The caller supplies formatted values and chooses the semantic tone.
/// No inference about whether increasing values are good or bad is made.
pub fn metric_card(ui: &mut Ui, metric: MetricView<'_>) {
    let visuals = ui.visuals();
    let color = match metric.tone {
        MetricTone::Neutral => visuals.weak_text_color(),
        MetricTone::Positive => {
            WorkbenchPalette::for_theme(if visuals.dark_mode {
                WorkbenchTheme::Dark
            } else {
                WorkbenchTheme::Light
            })
            .success
        }
        MetricTone::Attention => visuals.warn_fg_color,
    };
    Frame::new()
        .fill(visuals.window_fill)
        .stroke(Stroke::new(
            1.0,
            visuals.widgets.noninteractive.bg_stroke.color,
        ))
        .corner_radius(9)
        .inner_margin(14)
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(Label::new(RichText::new(metric.label).small().weak()).wrap());
            ui.add(Label::new(RichText::new(metric.value).size(28.0).strong()).wrap());
            ui.add(Label::new(RichText::new(metric.change).small().color(color)).wrap());
            if !metric.samples.is_empty() {
                ui.add_space(6.0);
                sparkline(ui, metric.samples, color);
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, RawInput, Shape};

    #[test]
    fn renders_label_value_change_and_sample_path() {
        let mut output = Context::default().run_ui(RawInput::default(), |ui| {
            metric_card(
                ui,
                MetricView {
                    label: "Records",
                    value: "1,240",
                    change: "Updated today",
                    tone: MetricTone::Positive,
                    samples: &[Some(2.0), Some(4.0)],
                },
            );
        });
        output.textures_delta.clear();
        for label in ["Records", "1,240", "Updated today"] {
            assert!(output.shapes.iter().any(
                |item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == label)
            ));
        }
        assert!(
            output
                .shapes
                .iter()
                .any(|item| matches!(&item.shape, Shape::Path(_)))
        );
    }
}
