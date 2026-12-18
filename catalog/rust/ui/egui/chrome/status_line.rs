//! Compact two-sided desktop status and context indicators.

use eframe::egui::{Align, Color32, Label, Layout, RichText, Sense, Ui, vec2};

/// Semantic indicator for the current application-supplied state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatusLevel {
    /// No notable activity.
    Neutral,
    /// Healthy or completed.
    Healthy,
    /// Work is in progress.
    Busy,
    /// Attention is required.
    Attention,
}

/// Data shown in the workbench footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatusLine<'a> {
    /// Human-readable state, independent of the status color.
    pub label: &'a str,
    /// Status indicator.
    pub level: StatusLevel,
    /// Optional workspace or connection context.
    pub context: &'a str,
    /// Optional right-aligned metadata.
    pub metadata: &'a str,
}

fn status_color(ui: &Ui, level: StatusLevel) -> Color32 {
    match level {
        StatusLevel::Neutral => ui.visuals().weak_text_color(),
        StatusLevel::Healthy => {
            if ui.visuals().dark_mode {
                Color32::from_rgb(119, 203, 166)
            } else {
                Color32::from_rgb(28, 113, 76)
            }
        }
        StatusLevel::Busy => ui.visuals().hyperlink_color,
        StatusLevel::Attention => ui.visuals().warn_fg_color,
    }
}

/// Displays text and a supplementary colored dot with trailing metadata on wide layouts.
pub fn status_line(ui: &mut Ui, status: StatusLine<'_>) {
    let compact = ui.available_width() < 560.0;
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(9.0, 15.0), Sense::hover());
        ui.painter()
            .circle_filled(rect.center(), 3.0, status_color(ui, status.level));
        ui.add(Label::new(RichText::new(status.label).small()).truncate());
        if !compact {
            ui.separator();
            ui.add(Label::new(RichText::new(status.context).small().weak()).truncate());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.add(Label::new(RichText::new(status.metadata).small().weak()).truncate());
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Pos2, RawInput, Rect, Shape};

    #[test]
    fn label_and_indicator_remain_visible_while_metadata_depends_on_width() {
        for (width, show_metadata) in [(220.0, false), (850.0, true)] {
            let mut output = Context::default().run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 80.0))),
                    ..Default::default()
                },
                |ui| {
                    status_line(
                        ui,
                        StatusLine {
                            label: "Ready",
                            level: StatusLevel::Healthy,
                            context: "Workspace",
                            metadata: "UTF-8",
                        },
                    );
                },
            );
            output.textures_delta.clear();
            let has_text = |label| {
                output.shapes.iter().any(
                    |item| matches!(&item.shape, Shape::Text(text) if text.galley.text() == label),
                )
            };
            assert!(has_text("Ready"));
            assert_eq!(has_text("UTF-8"), show_metadata);
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|item| matches!(item.shape, Shape::Circle(_)))
            );
        }
    }
}
