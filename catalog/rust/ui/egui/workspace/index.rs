modules! {
    "ui.egui.breadcrumbs@0.1.0" => "breadcrumbs.rs" {
        binding: stringify!(use app_components::breadcrumbs::breadcrumbs;),
        interface: "breadcrumbs(ui, &[Breadcrumb], current) -> Option<u64>",
        name: "Workspace breadcrumb trail",
        purpose: "Show an ordered hierarchy with clickable ancestors and a passive current location.",
        assumption: "Use stable unique location IDs and interpret navigation requests in the host.",
        example: "Navigate from a document to its project.",
        requires: &[],
        aliases: &["breadcrumbs", "hierarchy", "ancestor links"],
    }
    "ui.egui.document_tabs@0.1.0" => "document_tabs.rs" {
        binding: stringify!(use app_components::document_tabs::document_tabs;),
        interface: "document_tabs(ui, id, &[DocumentTab], active) -> Option<TabEvent>",
        name: "Document tabs",
        purpose: "Render scrollable tabs with activation, dirty indication and independent close requests.",
        assumption: "Document IDs and the tab strip ID remain stable. The host handles all requests.",
        example: "Switch between open files and request closing one.",
        requires: &["ui.egui.workbench_icon@0.1.0"],
        aliases: &["editor tabs", "document strip", "unsaved indicator"],
    }
    "ui.egui.page_header@0.1.0" => "page_header.rs" {
        binding: stringify!(use app_components::page_header::page_header;),
        interface: "page_header(ui, title, description, actions) -> R",
        name: "Workspace page header",
        purpose: "Present a readable wrapping page heading and description with a slot for actions.",
        assumption: "The caller supplies descriptive content and action handlers.",
        example: "Display a workspace view title and create action.",
        requires: &[],
        aliases: &["content heading", "page title", "page actions"],
    }
    "ui.egui.section_card@0.1.0" => "section_card.rs" {
        binding: stringify!(use app_components::section_card::section_card;),
        interface: "section_card(ui, title, description, content) -> R",
        name: "Workspace content card",
        purpose: "Group a title, optional description and caller content into a theme-aware section.",
        assumption: "The caller chooses the surrounding layout and owns content state.",
        example: "Display a grouped set of current results.",
        requires: &[],
        aliases: &["content panel", "section surface", "dashboard card"],
    }
    "ui.egui.workbench@0.1.0" => "workbench.rs" {
        architecture: true,
        binding: stringify!(use app_components::workbench::workbench;),
        interface: "workbench(ui, id, &mut WorkbenchState, &WorkbenchView, WorkbenchSlots) -> WorkbenchResponse",
        name: "Desktop workbench",
        purpose: "Bring document tabs, responsive navigation, an inspector and command search into one desktop window.",
        assumption: "Start with workbench::desktop_viewport(). Use stable IDs and host-owned selection and commands.",
        example: "Assemble a native desktop editor with content and inspector slots.",
        requires: &["ui.egui.window_chrome@0.1.0", "ui.egui.command_palette@0.1.0", "ui.egui.document_tabs@0.1.0", "ui.egui.inspector_panel@0.1.0", "ui.egui.navigation_list@0.1.0", "ui.egui.navigation_rail@0.1.0", "ui.egui.navigation_sidebar@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0", "ui.egui.workbench_titlebar@0.1.0"],
        aliases: &["desktop shell", "app workbench", "workspace architecture", "desktop dashboard layout"],
    }
    "ui.egui.save_workspace@0.1.0" => "save_workspace.rs" {
        architecture: true,
        binding: stringify!(use app_components::save_workspace::SaveWorkspace;),
        interface: "SaveWorkspace::default().show(ui, &mut session, &mut draft, actions, edit, encode)",
        name: "Local document editor with background saves",
        purpose: "Wrap an egui editor in adaptive chrome with a save shortcut, retry and journal status.",
        assumption: "Start with save_workspace::desktop_viewport(). Keep one workspace per parent. Both actions and edit take (&mut Ui, &mut T) and return true on change. encode(&T) returns Vec<Mutation> without I/O. Host handles close and calls session.finish() off the UI thread.",
        example: "LocalStore, SaveSession, SaveStatus and Mutation are re-exported here. Set shortcut_suspended when a modal owns the keyboard.",
        requires: &["ui.egui.window_chrome@0.1.0", "storage.save_session@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0"],
        aliases: &["save workspace", "egui editor with background save", "offline desktop editor", "persistent document editor"],
    }
}
