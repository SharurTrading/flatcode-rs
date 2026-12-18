modules! {
    "ui.egui.command_palette@0.1.0" => "command_palette.rs" {
        binding: stringify!(use app_components::command_palette::command_palette;),
        interface: "command_palette(ctx, id, &Style, &mut CommandPaletteState, &[WorkbenchCommand]) -> Option<u64>",
        name: "Modal command palette",
        purpose: "Search labelled host commands and activate a match with mouse or keyboard.",
        assumption: "Use stable unique command IDs and caller-owned palette state.",
        example: "Find and run a workspace command.",
        requires: &[],
        aliases: &["command search", "command menu", "keyboard navigation"],
    }
    "ui.egui.navigation_list@0.1.0" => "navigation_list.rs" {
        binding: stringify!(use app_components::navigation_list::navigation_list;),
        interface: "navigation_list(ui, &[NavGroup], selected) -> Option<u64>",
        name: "Grouped navigation list",
        purpose: "Show stable labelled destinations with selected state and keyboard activation.",
        assumption: "Destination IDs are unique; selection and application navigation remain host-owned.",
        example: "Render workspace and history sections.",
        requires: &["ui.egui.workbench_icon@0.1.0"],
        aliases: &["sidebar navigation", "destination menu", "route list"],
    }
    "ui.egui.navigation_rail@0.1.0" => "navigation_rail.rs" {
        binding: stringify!(use app_components::navigation_rail::navigation_rail;),
        interface: "navigation_rail(ui, &[NavGroup], selected) -> Option<u64>",
        name: "Collapsed navigation rail",
        purpose: "Expose the same destinations as the expanded navigation in a compact vertical icon rail.",
        assumption: "Reuse unique destination IDs and selected value from the full navigation.",
        example: "Provide navigation when the sidebar is collapsed.",
        requires: &["ui.egui.navigation_list@0.1.0", "ui.egui.workbench_icon@0.1.0"],
        aliases: &["activity bar", "icon rail", "narrow navigation"],
    }
    "ui.egui.navigation_sidebar@0.1.0" => "navigation_sidebar.rs" {
        binding: stringify!(use app_components::navigation_sidebar::navigation_sidebar;),
        interface: "navigation_sidebar(ui, title, &[NavGroup], selected, context) -> Option<u64>",
        name: "Expanded navigation sidebar",
        purpose: "Render scrollable grouped navigation and a contextual content slot.",
        assumption: "Destination IDs are unique and the host handles navigation events.",
        example: "Add project context below the destination list.",
        requires: &["ui.egui.navigation_list@0.1.0"],
        aliases: &["left sidebar", "workspace explorer", "side navigation"],
    }
}
