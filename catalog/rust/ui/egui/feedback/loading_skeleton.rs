//! Zero-layout-shift placeholder skeletons for loading tables and detail views.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{CornerRadius, Sense, Stroke, StrokeKind, Ui, vec2};

/// Renders `rows` horizontal placeholder bars distinct from canvas, sidebar
/// and surface fills in both dark and light themes.
pub fn loading_skeleton_rows(ui: &mut Ui, theme: WorkbenchTheme, rows: usize, row_height: f32) {
    let palette = WorkbenchPalette::for_theme(theme);
    let height = if row_height.is_finite() {
        row_height.max(12.0)
    } else {
        12.0
    };
    let avail = ui.available_width().max(0.0);
    let widths = [0.72_f32, 0.56, 0.84, 0.64, 0.78];

    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        for &factor in widths.iter().cycle().take(rows) {
            let width = (avail * factor).min(avail);
            let (rect, _) = ui.allocate_exact_size(vec2(width, height), Sense::hover());
            ui.painter().rect(
                rect,
                CornerRadius::same(5),
                palette.hover,
                Stroke::new(1.0, palette.border.gamma_multiply(0.45)),
                StrokeKind::Inside,
            );
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Pos2, RawInput, Rect, Shape};

    #[test]
    fn draws_visible_clamped_bars_for_zero_small_and_multiple_rows() {
        for theme in [WorkbenchTheme::Dark, WorkbenchTheme::Light] {
            let palette = WorkbenchPalette::for_theme(theme);
            let ctx = Context::default();
            let mut empty_out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
                    ..Default::default()
                },
                |ui| {
                    loading_skeleton_rows(ui, theme, 0, 24.0);
                },
            );
            empty_out.textures_delta.clear();
            assert_eq!(empty_out.shapes, []);

            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 200.0))),
                    ..Default::default()
                },
                |ui| {
                    loading_skeleton_rows(ui, theme, 3, 4.0);
                },
            );
            out.textures_delta.clear();
            let rects: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Rect(r) => Some(r),
                    _ => None,
                })
                .collect();
            assert_eq!(rects.len(), 3);
            for r in rects {
                assert!(r.rect.height() >= 12.0);
                assert_ne!(r.fill, palette.canvas);
                assert_ne!(r.fill, palette.surface);
            }
        }
    }
}
