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
}
