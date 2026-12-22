modules! {
    "ui.egui.action_toolbar@0.1.0" => "action_toolbar.rs" {
        binding: stringify!(use app_components::action_toolbar::action_toolbar;),
        interface: "action_toolbar(ui, &[ToolbarAction]) -> Option<u64>",
        name: "Workspace action toolbar",
        purpose: "Render enabled and disabled labelled actions with priority emphasis and emit an activated ID.",
        assumption: "Actions have unique stable IDs; application logic handles the result.",
        example: "Render a primary save action and a disabled export action.",
        requires: &[],
        aliases: &["page actions", "toolbar buttons", "primary action"],
    }
    "ui.egui.command_launcher@0.1.0" => "command_launcher.rs" {
        binding: stringify!(use app_components::command_launcher::command_launcher;),
        interface: "command_launcher(ui, accept_shortcut) -> CommandLauncherResponse",
        name: "Command search launcher",
        purpose: "Show a command search affordance and consume the platform command shortcut.",
        assumption: "Only the active workbench accepts the shared shortcut.",
        example: "Open command search using the button or Command/Ctrl+K.",
        requires: &[],
        aliases: &["search launcher", "keyboard shortcut", "global search"],
    }
    "ui.egui.status_line@0.1.0" => "status_line.rs" {
        binding: stringify!(use app_components::status_line::status_line;),
        interface: "status_line(ui, StatusLine)",
        name: "Desktop status line",
        purpose: "Show a labelled status alongside workspace context and trailing metadata, adapting to narrow panes.",
        assumption: "The host supplies readable status text and metadata.",
        example: "Report a ready state and active workspace.",
        requires: &[],
        aliases: &["status bar", "footer", "workspace status"],
    }
    "ui.egui.window_chrome@0.1.0" => "window_chrome.rs" {
        binding: stringify!(use app_components::window_chrome::window_actions;),
        interface: "desktop_viewport() -> ViewportBuilder, window_actions(ui, actions) -> R",
        name: "Native window actions",
        purpose: "Keep native window controls and a draggable area beside a compact row of actions.",
        assumption: "Use a top panel with desktop_viewport(). macOS shares the native title bar. Other platforms keep system decorations.",
        example: "window_actions(ui, |ui| ui.button(\"Export\").clicked())",
        requires: &[],
        aliases: &["native title bar", "draggable toolbar", "window controls"],
    }
    "ui.egui.workbench_titlebar@0.1.0" => "workbench_titlebar.rs" {
        binding: stringify!(use app_components::workbench_titlebar::workbench_titlebar;),
        interface: "workbench_titlebar(ui, TitlebarView, toolbar) -> Option<TitlebarEvent>",
        name: "Workbench titlebar",
        purpose: "Group search, appearance, pane toggles and caller actions in one draggable row.",
        assumption: "The host owns and applies the control state and receives events.",
        example: "Compose the top bar of a desktop editor.",
        requires: &["ui.egui.window_chrome@0.1.0", "ui.egui.command_launcher@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["app header", "title bar", "desktop chrome"],
    }
    "ui.egui.segmented_control@0.1.0" => "segmented_control.rs" {
        binding: stringify!(use app_components::segmented_control::segmented_control;),
        interface: "segmented_control(ui, id, WorkbenchTheme, &[SegmentOption], selected: u64) -> Option<u64>",
        name: "Segmented pill switcher",
        purpose: "Render a compact bordered mode switcher with keyboard arrow navigation and disabled segments.",
        assumption: "Caller supplies a stable Id, owns selected ID and updates state when a new ID is returned.",
        example: "segmented_control(ui, id, theme, &options, active_id)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["segmented control", "mode switcher", "pill tabs"],
    }
    "ui.egui.split_button@0.1.0" => "split_button.rs" {
        binding: stringify!(use app_components::split_button::split_button;),
        interface: "split_button(ui, id, WorkbenchTheme, primary_label, enabled, &[SplitMenuItem]) -> Option<SplitButtonEvent>",
        name: "Primary split button",
        purpose: "Pair a primary action button with an attached dropdown menu chevron sharing height, border and disabled state.",
        assumption: "Supply stable unique ID and menu item IDs.",
        example: "split_button(ui, id, theme, \"Save\", true, &items)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["split button", "action dropdown", "primary menu button"],
    }
    "ui.egui.breadcrumb_bar@0.1.0" => "breadcrumb_bar.rs" {
        binding: stringify!(use app_components::breadcrumb_bar::breadcrumb_bar;),
        interface: "breadcrumb_bar(ui, id, WorkbenchTheme, &[CrumbItem], current) -> Option<u64>",
        name: "Single-row collapsing breadcrumb bar",
        purpose: "Display clickable ancestor segments separated by chevrons on a single row, collapsing middle segments into an overflow menu when narrow.",
        assumption: "Supply stable unique IDs for ancestors and a passive current segment label.",
        example: "breadcrumb_bar(ui, id, theme, &ancestors, \"Summary.rs\")",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["breadcrumb bar", "collapsing path", "header breadcrumbs"],
    }
    "ui.egui.icon_action_group@0.1.0" => "icon_action_group.rs" {
        binding: stringify!(use app_components::icon_action_group::icon_action_group;),
        interface: "icon_action_group(ui, id, WorkbenchTheme, &[IconAction]) -> Option<u64>",
        name: "Icon action group strip",
        purpose: "Render a hairline bordered strip of WorkbenchIcon buttons with tooltips, accessible labels, selected highlight and disabled state.",
        assumption: "Supply unique stable action IDs and handle activation outside the widget.",
        example: "icon_action_group(ui, id, theme, &actions)",
        requires: &["ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["icon toolbar", "button group", "action strip"],
    }
}
