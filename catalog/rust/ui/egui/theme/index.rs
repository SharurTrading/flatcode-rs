modules! {
    "ui.egui.workbench_icon@0.1.0" => "workbench_icon.rs" {
        binding: stringify!(use app_components::workbench_icon::workbench_icon_button;),
        interface: "workbench_icon_button(ui, WorkbenchIcon, label, selected) -> Response",
        name: "Workbench line icons",
        purpose: "Draw scalable symbols and provide accessible keyboard-focusable icon controls.",
        assumption: "Provide a distinct action label and stable UI identity.",
        example: "Add sidebar and close controls.",
        requires: &[],
        aliases: &["line icons", "icon button", "desktop symbols"],
    }
    "ui.egui.workbench_palette@0.1.0" => "workbench_palette.rs" {
        binding: stringify!(use app_components::workbench_palette::WorkbenchPalette;),
        interface: "WorkbenchPalette::for_theme(WorkbenchTheme) -> WorkbenchPalette",
        name: "Workbench color palette",
        purpose: "Provide coordinated neutral surfaces, readable semantic colors and light and dark appearance.",
        assumption: "The host selects the appearance and applies palette roles consistently.",
        example: "Use matching canvas and sidebar colors.",
        requires: &[],
        aliases: &["semantic colors", "dark light", "color system"],
    }
    "ui.egui.workbench_style@0.1.0" => "workbench_style.rs" {
        binding: stringify!(use app_components::workbench_style::workbench_style;),
        interface: "workbench_style(WorkbenchTheme) -> Style",
        name: "Workbench appearance style",
        purpose: "Apply coherent fonts, spacing, surface, focus and selection visuals to egui.",
        assumption: "Use egui proportional and monospace fonts and set the style in a UI scope or context.",
        example: "Style a native desktop workspace.",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["desktop typography", "spacing", "dark light theme", "dark desktop styling", "egui design system"],
    }
    "ui.egui.theme_tokens@0.1.0" => "theme_tokens.rs" {
        binding: stringify!(use app_components::theme_tokens::ThemeTokens;),
        interface: "ThemeTokens::for_density(UiDensity) -> ThemeTokens",
        name: "Desktop density and spacing tokens",
        purpose: "Share coordinated chrome height, row height, control targets, padding and radii across Compact and Comfortable presets.",
        assumption: "Apply consistently alongside WorkbenchPalette and workbench_style.",
        example: "let tokens = ThemeTokens::for_density(UiDensity::Compact);",
        requires: &[],
        aliases: &["spacing tokens", "compact density", "design tokens", "ui scale", "theme tokens"],
    }
    "ui.egui.contrast_check@0.1.0" => "contrast_check.rs" {
        binding: stringify!(use app_components::contrast_check::contrast_ratio;),
        interface: "relative_luminance(Color32) -> f64, contrast_ratio(fg, bg) -> f64, accessible_foreground(bg, dark, light) -> Color32",
        name: "WCAG contrast checker",
        purpose: "Compute sRGB relative luminance and WCAG 2.1 contrast ratios and pick readable foreground colors automatically.",
        assumption: "Treats inputs as opaque sRGB colors (alpha ignored).",
        example: "assert!(contrast_ratio(fg, bg) >= WCAG_AA_TEXT);",
        requires: &[],
        aliases: &["wcag contrast", "accessible color", "luminance ratio"],
    }
}
