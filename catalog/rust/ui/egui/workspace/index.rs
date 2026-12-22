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
    "ui.egui.diagnostics_workspace@0.1.0" => "diagnostics_workspace.rs" {
        architecture: true,
        binding: stringify!(use app_components::diagnostics_workspace::DiagnosticsWorkspace;),
        interface: "DiagnosticsWorkspace::default().show(ui, id, diagnostics, output, open, main) -> DiagnosticsResponse<R>",
        name: "Desktop diagnostics drawer workspace",
        purpose: "Compose a resizable drawer with diagnostics and tool output slots, preserving primary editor rendering and selected tool.",
        assumption: "Use stable diagnostic and drawer IDs. The caller owns logs and handles activation requests.",
        example: "Inspect build diagnostics without leaving an editor.",
        requires: &["ui.egui.diagnostic_browser@0.1.0", "ui.egui.pane_switcher@0.1.0", "ui.egui.tool_console@0.1.0", "ui.egui.tool_drawer@0.1.0"],
        aliases: &["problems and output", "build workspace", "diagnostics drawer"],
    }
    "ui.egui.filtered_console@0.1.0" => "filtered_console.rs" {
        architecture: true,
        binding: stringify!(use app_components::filtered_console::FilteredConsole;),
        interface: "FilteredConsole::default().show(ui, id, &[ConsoleLine])",
        name: "Filterable output console",
        purpose: "Search caller-provided console entries by source and message and retain tail-follow preference.",
        assumption: "Host owns bounded ordered output. Use a stable scroll ID.",
        example: "Inspect errors from a long-running desktop task.",
        requires: &["ui.egui.tool_console@0.1.0"],
        aliases: &["log filtering", "output search", "follow tail"],
    }
    "ui.egui.pane_switcher@0.1.0" => "pane_switcher.rs" {
        binding: stringify!(use app_components::pane_switcher::pane_switcher;),
        interface: "pane_switcher(ui, &[PaneChoice], &mut Option<u64>)",
        name: "Context pane switcher",
        purpose: "Reconcile the selected pane with caller-supplied enabled panes and render compact selector tabs.",
        assumption: "Pane IDs are unique. The caller owns each pane's content and uses the reconciled selection.",
        example: "Switch between output and problems panels.",
        requires: &[],
        aliases: &["panel tabs", "context views", "pane selector"],
    }
    "ui.egui.tool_console@0.1.0" => "tool_console.rs" {
        binding: stringify!(use app_components::tool_console::tool_console;),
        interface: "tool_console(ui, id, &[ConsoleLine], follow_tail)",
        name: "Read-only tool console",
        purpose: "Present ordered log lines with semantic emphasis, selectable text and optional tail following.",
        assumption: "The host owns the bounded log buffer and formats source timestamps.",
        example: "Display background build or import output.",
        requires: &[],
        aliases: &["build output", "log panel", "task console"],
    }
    "ui.egui.tool_drawer@0.1.0" => "tool_drawer.rs" {
        binding: stringify!(use app_components::tool_drawer::tool_drawer;),
        interface: "tool_drawer(ui, id, open, drawer, main) -> DrawerResponse",
        name: "Resizable bottom tool drawer",
        purpose: "Mount a persistent resizable bottom panel only while open, keeping primary content present.",
        assumption: "Use a stable ID and provide renderer closures for drawer and main content.",
        example: "Show problems, output or tasks beneath an editor.",
        requires: &[],
        aliases: &["bottom panel", "tool drawer"],
    }
    "ui.egui.workspace_history_bar@0.1.0" => "workspace_history_bar.rs" {
        architecture: true,
        binding: stringify!(use app_components::workspace_history_bar::workspace_history_bar;),
        interface: "workspace_history_bar(ui, &mut LocationHistory<T>, label) -> Option<&T>",
        name: "Workspace history chrome",
        purpose: "Render backward and forward navigation actions and report the destination only after successful movement.",
        assumption: "Place controls in caller chrome; use a stable location history and label formatter.",
        example: "Navigate previous and next workspace locations.",
        requires: &["ui.egui.location_history@0.1.0"],
        aliases: &["history toolbar", "back forward controls"],
    }
    "ui.egui.master_detail_shell@0.1.0" => "master_detail_shell.rs" {
        architecture: true,
        binding: stringify!(use app_components::master_detail_shell::master_detail_shell;),
        interface: "master_detail_shell(ui, id, &mut MasterDetailState, &MasterDetailView, MasterDetailSlots) -> MasterDetailResponse",
        name: "Responsive master-detail shell",
        purpose: "Compose single-row chrome, filter segments, loading/error/empty states, responsive split panes and status line.",
        assumption: "Start with master_detail_shell::desktop_viewport(). No application name is shown in chrome. Host owns records, selection and actions.",
        example: "master_detail_shell(ui, id, &mut state, &view, slots)",
        requires: &["ui.egui.activity_strip@0.1.0", "ui.egui.empty_state@0.1.0", "ui.egui.error_banner@0.1.0", "ui.egui.loading_skeleton@0.1.0", "ui.egui.record_split_view@0.1.0", "ui.egui.segmented_control@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.window_chrome@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0"],
        aliases: &["master detail app", "split workspace shell", "record browser shell"],
    }
    "ui.egui.dashboard_shell@0.1.0" => "dashboard_shell.rs" {
        architecture: true,
        binding: stringify!(use app_components::dashboard_shell::dashboard_shell;),
        interface: "dashboard_shell(ui, id, &mut DashboardState, &DashboardView, DashboardSlots) -> DashboardResponse",
        name: "Responsive KPI dashboard shell",
        purpose: "Compose single-row timeframe chrome, auto-reflowing metric tiles, dual chart slots, activity strip and error banner.",
        assumption: "Start with dashboard_shell::desktop_viewport(). Metric grid switches cleanly between 4, 2 and 1 columns based on available width.",
        example: "dashboard_shell(ui, id, &mut state, &view, slots)",
        requires: &["ui.egui.activity_strip@0.1.0", "ui.egui.error_banner@0.1.0", "ui.egui.metric_card@0.1.0", "ui.egui.segmented_control@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.window_chrome@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0"],
        aliases: &["kpi dashboard", "analytics shell", "metrics workspace"],
    }
    "ui.egui.settings_shell@0.1.0" => "settings_shell.rs" {
        architecture: true,
        binding: stringify!(use app_components::settings_shell::settings_shell;),
        interface: "settings_shell(ui, id, &mut SettingsShellState, categories, unsaved_count, status, content) -> SettingsShellResponse",
        name: "Searchable desktop settings shell",
        purpose: "Compose live setting search, All/Modified switch, category sidebar and conditional Save/Discard footer.",
        assumption: "Start with settings_shell::desktop_viewport(). Below 700pt width the sidebar switches to an inline category ComboBox.",
        example: "settings_shell(ui, id, &mut state, &categories, unsaved, status, body)",
        requires: &["ui.egui.segmented_control@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.window_chrome@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0"],
        aliases: &["settings window", "preferences shell", "searchable settings"],
    }
    "ui.egui.data_explorer_shell@0.1.0" => "data_explorer_shell.rs" {
        architecture: true,
        binding: stringify!(use app_components::data_explorer_shell::data_explorer_shell;),
        interface: "data_explorer_shell(ui, id, &mut DataExplorerState, &DataExplorerView, DataExplorerSlots) -> DataExplorerResponse",
        name: "Data explorer workspace shell",
        purpose: "Compose compact grid toolbar, bulk action bar, loading/error/empty states, table slot and adaptive inspector drawer/modal.",
        assumption: "Start with data_explorer_shell::desktop_viewport(). Inspector renders as a side panel on wide viewports and a themed modal below 960pt.",
        example: "data_explorer_shell(ui, id, &mut state, &view, slots)",
        requires: &["ui.egui.action_toolbar@0.1.0", "ui.egui.bulk_action_bar@0.1.0", "ui.egui.data_grid_toolbar@0.1.0", "ui.egui.empty_state@0.1.0", "ui.egui.error_banner@0.1.0", "ui.egui.inspector_panel@0.1.0", "ui.egui.loading_skeleton@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.theme_tokens@0.1.0", "ui.egui.window_chrome@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0"],
        aliases: &["data explorer", "table workspace", "crud shell", "inspector table app"],
    }
    "ui.egui.reconciliation_shell@0.1.0" => "reconciliation_shell.rs" {
        architecture: true,
        binding: stringify!(use app_components::reconciliation_shell::reconciliation_shell;),
        interface: "reconciliation_shell(ui, id, &mut ReconciliationState, &ReconciliationView, ReconciliationSlots) -> ReconciliationResponse",
        name: "Reconciliation review shell",
        purpose: "Compose filterable diff workspace with a commit action gated on zero unresolved conflicts.",
        assumption: "Start with reconciliation_shell::desktop_viewport(). Host supplies unresolved_conflicts and performs the merge when commit is true.",
        example: "reconciliation_shell(ui, id, &mut state, &view, slots)",
        requires: &["ui.egui.record_split_view@0.1.0", "ui.egui.segmented_control@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.window_chrome@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0"],
        aliases: &["conflict review shell", "merge workspace", "reconciliation app"],
    }
    "ui.egui.import_review_shell@0.1.0" => "import_review_shell.rs" {
        architecture: true,
        binding: stringify!(use app_components::import_review_shell::import_review_shell;),
        interface: "import_review_shell(ui, id, &mut ImportReviewState, &ImportReviewView, preview_slot) -> ImportReviewResponse",
        name: "Import review workspace shell",
        purpose: "Compose ordered import workflow steps, error banner, preview slot and validation-gated commit chrome.",
        assumption: "Start with import_review_shell::desktop_viewport(). Host owns parsing, validation and quarantine logic and sets can_commit.",
        example: "import_review_shell(ui, id, &mut state, &view, preview)",
        requires: &["ui.egui.error_banner@0.1.0", "ui.egui.status_line@0.1.0", "ui.egui.window_chrome@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0", "ui.egui.workflow_steps@0.1.0"],
        aliases: &["import wizard shell", "csv import review", "batch review workspace"],
    }
    "ui.egui.tree_explorer_shell@0.1.0" => "tree_explorer_shell.rs" {
        architecture: true,
        binding: stringify!(use app_components::tree_explorer_shell::tree_explorer_shell;),
        interface: "tree_explorer_shell(ui, id, &mut TreeExplorerState, &TreeExplorerView, TreeExplorerSlots) -> TreeExplorerResponse",
        name: "IDE-style tree explorer shell",
        purpose: "Compose single-row window chrome, collapsible left tree sidebar (modal below 760pt), main canvas slot, optional bottom drawer and status line.",
        assumption: "Start with tree_explorer_shell::desktop_viewport(). No application name is shown in chrome. Host owns tree nodes and drawer contents.",
        example: "tree_explorer_shell(ui, id, &mut state, &view, slots)",
        requires: &["ui.egui.status_line@0.1.0", "ui.egui.theme_tokens@0.1.0", "ui.egui.tool_drawer@0.1.0", "ui.egui.window_chrome@0.1.0", "ui.egui.workbench_icon@0.1.0", "ui.egui.workbench_palette@0.1.0", "ui.egui.workbench_style@0.1.0"],
        aliases: &["tree explorer", "ide shell", "collapsible sidebar workspace"],
    }
}
