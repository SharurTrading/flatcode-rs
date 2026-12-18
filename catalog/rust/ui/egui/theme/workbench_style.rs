//! Cohesive typography, spacing and interaction styling for workbench widgets.

use eframe::egui::{
    Color32, CornerRadius, FontFamily, FontId, Margin, Stroke, Style, TextStyle, Visuals, vec2,
};

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};

/// Builds a complete egui style for the selected workbench appearance.
///
/// Assign it to a context for global styling or to a scoped UI. The default
/// egui proportional and monospace font families require no extra font assets.
#[must_use]
pub fn workbench_style(theme: WorkbenchTheme) -> Style {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut style = Style {
        visuals: match theme {
            WorkbenchTheme::Dark => Visuals::dark(),
            WorkbenchTheme::Light => Visuals::light(),
        },
        ..Style::default()
    };
    style.text_styles = [
        (
            TextStyle::Small,
            FontId::new(11.5, FontFamily::Proportional),
        ),
        (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
        (
            TextStyle::Button,
            FontId::new(13.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Heading,
            FontId::new(24.0, FontFamily::Proportional),
        ),
        (
            TextStyle::Monospace,
            FontId::new(12.5, FontFamily::Monospace),
        ),
    ]
    .into();
    style.spacing.item_spacing = vec2(8.0, 7.0);
    style.spacing.button_padding = vec2(10.0, 4.0);
    style.spacing.interact_size = vec2(34.0, 28.0);
    style.spacing.window_margin = Margin::same(16);
    style.spacing.menu_margin = Margin::same(8);
    let visuals = &mut style.visuals;
    visuals.override_text_color = Some(palette.text);
    visuals.weak_text_color = Some(palette.muted);
    visuals.panel_fill = palette.canvas;
    visuals.window_fill = palette.surface;
    visuals.extreme_bg_color = palette.canvas;
    visuals.faint_bg_color = palette.sidebar;
    visuals.text_edit_bg_color = Some(palette.surface);
    visuals.window_stroke = Stroke::new(1.0, palette.border);
    visuals.window_corner_radius = CornerRadius::same(10);
    visuals.menu_corner_radius = CornerRadius::same(8);
    visuals.hyperlink_color = palette.accent;
    visuals.warn_fg_color = palette.warning;
    visuals.error_fg_color = palette.error;
    visuals.selection.bg_fill = palette.selected;
    visuals.selection.stroke = Stroke::new(1.0, palette.accent);
    for (widget, fill, weak_fill, stroke) in [
        (
            &mut visuals.widgets.noninteractive,
            palette.canvas,
            palette.canvas,
            palette.border,
        ),
        (
            &mut visuals.widgets.inactive,
            palette.surface,
            palette.surface,
            palette.border,
        ),
        (
            &mut visuals.widgets.hovered,
            palette.hover,
            palette.hover,
            palette.muted,
        ),
        (
            &mut visuals.widgets.active,
            palette.selected,
            palette.selected,
            palette.accent,
        ),
        (
            &mut visuals.widgets.open,
            palette.selected,
            palette.selected,
            palette.accent,
        ),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = weak_fill;
        widget.bg_stroke = Stroke::new(1.0, stroke);
        widget.fg_stroke = Stroke::new(1.0, palette.text);
        widget.corner_radius = CornerRadius::same(6);
        widget.expansion = 0.0;
    }
    visuals.widgets.noninteractive.weak_bg_fill = Color32::TRANSPARENT;
    style
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_applies_theme_palette_focus_hierarchy_and_spacing() {
        for theme in [WorkbenchTheme::Dark, WorkbenchTheme::Light] {
            let palette = WorkbenchPalette::for_theme(theme);
            let style = workbench_style(theme);
            assert_eq!(style.visuals.panel_fill, palette.canvas);
            assert_eq!(style.visuals.weak_text_color(), palette.muted);
            assert_eq!(style.visuals.selection.stroke.color, palette.accent);
            assert_ne!(
                style.visuals.widgets.active.bg_stroke,
                style.visuals.widgets.inactive.bg_stroke
            );
            assert!(
                style.text_styles[&TextStyle::Heading].size
                    > style.text_styles[&TextStyle::Body].size
            );
            assert_eq!(style.visuals.dark_mode, theme == WorkbenchTheme::Dark);
            assert!(style.spacing.interact_size.y >= 28.0);
        }
    }
}
