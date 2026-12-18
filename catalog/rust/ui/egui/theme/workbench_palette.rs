//! An understated, high-contrast palette for desktop workspaces.

use eframe::egui::Color32;

/// The workbench appearance selected by the host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorkbenchTheme {
    /// Graphite surfaces and cool neutral text.
    #[default]
    Dark,
    /// Warm white surfaces and dark neutral text.
    Light,
}

impl WorkbenchTheme {
    /// Switches between the two appearances.
    #[must_use]
    pub const fn toggled(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }
}

/// Coordinated colors for distinct workspace surfaces and text roles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkbenchPalette {
    /// The central canvas.
    pub canvas: Color32,
    /// Navigation and inspector surfaces.
    pub sidebar: Color32,
    /// Elevated surfaces and field backgrounds.
    pub surface: Color32,
    /// Subtle interactive hover surface.
    pub hover: Color32,
    /// Selected surface.
    pub selected: Color32,
    /// Dividers and outlines.
    pub border: Color32,
    /// Primary readable text.
    pub text: Color32,
    /// Secondary readable text.
    pub muted: Color32,
    /// Selection and primary action color.
    pub accent: Color32,
    /// Successful state color.
    pub success: Color32,
    /// Attention state color.
    pub warning: Color32,
    /// Error state color.
    pub error: Color32,
}

impl WorkbenchPalette {
    /// Returns a full palette for the chosen mode.
    #[must_use]
    pub const fn for_theme(theme: WorkbenchTheme) -> Self {
        match theme {
            WorkbenchTheme::Dark => Self {
                canvas: Color32::from_rgb(22, 24, 27),
                sidebar: Color32::from_rgb(28, 30, 34),
                surface: Color32::from_rgb(35, 38, 43),
                hover: Color32::from_rgb(44, 47, 54),
                selected: Color32::from_rgb(37, 53, 66),
                border: Color32::from_rgb(52, 56, 63),
                text: Color32::from_rgb(231, 234, 240),
                muted: Color32::from_rgb(159, 168, 180),
                accent: Color32::from_rgb(135, 193, 222),
                success: Color32::from_rgb(119, 203, 166),
                warning: Color32::from_rgb(232, 185, 114),
                error: Color32::from_rgb(240, 147, 145),
            },
            WorkbenchTheme::Light => Self {
                canvas: Color32::from_rgb(250, 249, 246),
                sidebar: Color32::from_rgb(242, 241, 238),
                surface: Color32::from_rgb(255, 254, 251),
                hover: Color32::from_rgb(232, 232, 229),
                selected: Color32::from_rgb(219, 233, 238),
                border: Color32::from_rgb(212, 214, 214),
                text: Color32::from_rgb(33, 40, 47),
                muted: Color32::from_rgb(88, 98, 109),
                accent: Color32::from_rgb(22, 107, 145),
                success: Color32::from_rgb(28, 113, 76),
                warning: Color32::from_rgb(151, 92, 20),
                error: Color32::from_rgb(167, 49, 53),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f64 {
        let linear = |channel: u8| {
            let channel = f64::from(channel) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    }

    #[test]
    fn both_themes_have_readable_contrast_and_distinct_surfaces() {
        for theme in [WorkbenchTheme::Dark, WorkbenchTheme::Light] {
            let colors = WorkbenchPalette::for_theme(theme);
            for foreground in [
                colors.text,
                colors.muted,
                colors.accent,
                colors.success,
                colors.warning,
                colors.error,
            ] {
                for background in [colors.canvas, colors.sidebar, colors.surface] {
                    let (fg, bg) = (luminance(foreground), luminance(background));
                    assert!((fg.max(bg) + 0.05) / (fg.min(bg) + 0.05) >= 4.5);
                }
            }
            assert_ne!(colors.canvas, colors.sidebar);
            assert_eq!(theme.toggled().toggled(), theme);
        }
    }
}
