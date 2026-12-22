//! WCAG 2.1 relative luminance and contrast ratio verification for opaque sRGB colors.

use eframe::egui::Color32;

/// Minimum contrast ratio for normal body text under WCAG AA.
pub const WCAG_AA_TEXT: f64 = 4.5;
/// Minimum contrast ratio for large text and non-text UI boundaries under WCAG AA.
pub const WCAG_AA_UI: f64 = 3.0;
/// Minimum contrast ratio for enhanced body text under WCAG AAA.
pub const WCAG_AAA_TEXT: f64 = 7.0;

/// Computes sRGB relative luminance in `0.0..=1.0` from RGB channels (alpha is ignored).
#[must_use]
pub fn relative_luminance(color: Color32) -> f64 {
    let channel = |byte: u8| {
        let s = f64::from(byte) / 255.0;
        if s <= 0.04045 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(color.r()) + 0.7152 * channel(color.g()) + 0.0722 * channel(color.b())
}

/// Computes the WCAG contrast ratio (`1.0..=21.0`) between two opaque sRGB colors.
#[must_use]
pub fn contrast_ratio(foreground: Color32, background: Color32) -> f64 {
    let l1 = relative_luminance(foreground);
    let l2 = relative_luminance(background);
    let lighter = l1.max(l2);
    let darker = l1.min(l2);
    (lighter + 0.05) / (darker + 0.05)
}

/// Chooses the higher-contrast candidate (`dark_choice` or `light_choice`)
/// against `background`. Ties prefer `dark_choice`.
#[must_use]
pub fn accessible_foreground(
    background: Color32,
    dark_choice: Color32,
    light_choice: Color32,
) -> Color32 {
    if contrast_ratio(dark_choice, background) >= contrast_ratio(light_choice, background) {
        dark_choice
    } else {
        light_choice
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_exact_luminance_branches_and_symmetric_contrast_ratio() {
        let bw = contrast_ratio(Color32::BLACK, Color32::WHITE);
        let wb = contrast_ratio(Color32::WHITE, Color32::BLACK);
        assert!((bw - 21.0).abs() < 0.01);
        assert!((bw - wb).abs() < 1e-9);
        assert!((contrast_ratio(Color32::GRAY, Color32::GRAY) - 1.0).abs() < 1e-9);
        // Exercise linear sRGB branch (byte 10 / 255 = 0.0392 <= 0.04045) vs gamma branch.
        let linear = relative_luminance(Color32::from_rgb(10, 10, 10));
        let gamma = relative_luminance(Color32::from_rgb(20, 20, 20));
        assert!((linear - (10.0 / 255.0) / 12.92).abs() < 1e-9);
        assert!(gamma > linear);
        // Mid-gray #767676 on white sits just above WCAG AA (4.54:1).
        let aa_pair = contrast_ratio(Color32::from_rgb(0x76, 0x76, 0x76), Color32::WHITE);
        assert!((WCAG_AA_TEXT..4.6).contains(&aa_pair));
    }

    #[test]
    fn selects_readable_foreground_and_prefers_dark_on_exact_ties() {
        let dark = Color32::from_rgb(20, 22, 26);
        let light = Color32::from_rgb(245, 245, 242);
        assert_eq!(accessible_foreground(dark, dark, light), light);
        assert_eq!(accessible_foreground(light, dark, light), dark);
        assert!(contrast_ratio(light, dark) >= WCAG_AAA_TEXT);
        let mid = Color32::from_rgb(128, 128, 128);
        assert_eq!(accessible_foreground(mid, dark, dark), dark);
    }
}
