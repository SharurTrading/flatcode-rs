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
        aliases: &["theme tokens", "dark light", "color system"],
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
}
