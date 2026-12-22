//! Geometric density, spacing and radius tokens for modern desktop workspaces.

/// Visual density preset selectable by the user or viewport width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiDensity {
    /// Tighter rows and controls suited to data grids and IDE toolbars.
    Compact,
    /// Balanced spacing suited to forms, inspectors and dashboards.
    #[default]
    Comfortable,
}

/// Shared geometric design tokens for desktop chrome, controls and surfaces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ThemeTokens {
    /// Single-row chrome / titlebar height in logical points.
    pub chrome_height: f32,
    /// Minimum interactive button or input height.
    pub control_height: f32,
    /// Standard row height inside lists and virtual tables.
    pub row_height: f32,
    /// Compact status-line height.
    pub status_height: f32,
    /// Small icon side length.
    pub icon_sm: f32,
    /// Standard icon side length.
    pub icon_md: f32,
    /// Horizontal gap between sibling controls.
    pub gap_x: f32,
    /// Vertical gap between stacked rows.
    pub gap_y: f32,
    /// Inner margin for sidebars, cards and panels.
    pub panel_padding: f32,
    /// Corner radius for buttons, inputs and pills.
    pub radius_control: u8,
    /// Corner radius for cards, menus and dialogs.
    pub radius_surface: u8,
    /// Hairline border width.
    pub border_width: f32,
}

impl ThemeTokens {
    /// Returns coordinated geometric tokens for `density`.
    #[must_use]
    pub const fn for_density(density: UiDensity) -> Self {
        match density {
            UiDensity::Compact => Self {
                chrome_height: 36.0,
                control_height: 26.0,
                row_height: 24.0,
                status_height: 24.0,
                icon_sm: 14.0,
                icon_md: 16.0,
                gap_x: 6.0,
                gap_y: 4.0,
                panel_padding: 10.0,
                radius_control: 5,
                radius_surface: 8,
                border_width: 1.0,
            },
            UiDensity::Comfortable => Self {
                chrome_height: 40.0,
                control_height: 30.0,
                row_height: 30.0,
                status_height: 26.0,
                icon_sm: 15.0,
                icon_md: 18.0,
                gap_x: 8.0,
                gap_y: 7.0,
                panel_padding: 14.0,
                radius_control: 6,
                radius_surface: 10,
                border_width: 1.0,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_density_is_tighter_across_tokens_while_preserving_targets() {
        assert_eq!(UiDensity::default(), UiDensity::Comfortable);
        let compact = ThemeTokens::for_density(UiDensity::Compact);
        let comfortable = ThemeTokens::for_density(UiDensity::Comfortable);
        for t in [compact, comfortable] {
            for v in [
                t.chrome_height,
                t.control_height,
                t.row_height,
                t.status_height,
                t.icon_sm,
                t.icon_md,
                t.gap_x,
                t.gap_y,
                t.panel_padding,
                t.border_width,
            ] {
                assert!(v.is_finite() && v > 0.0);
            }
            assert!(t.icon_sm < t.icon_md);
            assert!(t.radius_control < t.radius_surface);
        }
        assert!(compact.chrome_height < comfortable.chrome_height);
        assert!(compact.row_height < comfortable.row_height);
        assert!(compact.control_height < comfortable.control_height);
        assert!(compact.control_height >= 24.0);
        assert!(comfortable.control_height >= 28.0);
        assert!(compact.gap_x <= comfortable.gap_x);
        assert!(compact.gap_y <= comfortable.gap_y);
        assert!(compact.panel_padding <= comfortable.panel_padding);
    }
}
