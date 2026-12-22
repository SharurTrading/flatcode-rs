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
    "ui.egui.destination_switcher@0.1.0" => "destination_switcher.rs" {
        binding: stringify!(use app_components::destination_switcher::destination_switcher;),
        interface: "destination_switcher(ui, &[Destination], active) -> Option<u64>",
        name: "Recent destination switcher",
        purpose: "Expose a compact list of recent destinations with their disambiguating context.",
        assumption: "Caller passes unique ordered destinations and owns activation.",
        example: "Switch between same-name documents in different folders.",
        requires: &[],
        aliases: &["quick open", "recent documents", "switch editor"],
    }
    "ui.egui.jump_to_line@0.1.0" => "jump_to_line.rs" {
        binding: stringify!(use app_components::jump_to_line::jump_to_line;),
        interface: "jump_to_line(ui, &mut String, NonZeroUsize) -> Option<usize>",
        name: "Validated go to line control",
        purpose: "Accept a one-based line number within the current document bounds, retaining invalid input.",
        assumption: "Provide positive line count including any final empty line.",
        example: "Jump to a precise source location.",
        requires: &[],
        aliases: &["go to line", "line navigation"],
    }
    "ui.egui.keybinding_conflicts@0.1.0" => "keybinding_conflicts.rs" {
        binding: stringify!(use app_components::keybinding_conflicts::keybinding_conflicts;),
        interface: "keybinding_conflicts(&[BindingEntry]) -> Vec<BindingConflict>",
        name: "Scoped keyboard binding conflicts",
        purpose: "Report command pairs sharing an identical keyboard shortcut in the same scope.",
        assumption: "Supply each command binding once per scope; scope IDs are caller-defined and only exact shortcut collisions are considered.",
        example: "Review conflicting editor keyboard shortcuts.",
        requires: &[],
        aliases: &["shortcut collision", "keybindings"],
    }
    "ui.egui.location_history@0.1.0" => "location_history.rs" {
        binding: stringify!(use app_components::location_history::LocationHistory;),
        interface: "LocationHistory<T>::visit, back, forward, current",
        name: "Bounded location history",
        purpose: "Track browser-like navigation with backward and forward destinations and a bounded trail.",
        assumption: "Use immutable comparable location values with positive history capacity.",
        example: "Return to previous file or inspector location.",
        requires: &[],
        aliases: &["back forward navigation", "history stack"],
    }
    "ui.egui.outline_tree@0.1.0" => "outline_tree.rs" {
        binding: stringify!(use app_components::outline_tree::outline_tree;),
        interface: "outline_tree(ui, &[OutlineNode], selected, &mut BTreeSet<u64>) -> Option<u64>",
        name: "Expandable document outline",
        purpose: "Render hierarchical destinations with caller-owned expansion and selected destination.",
        assumption: "Provide finite trees with stable unique IDs. Expanded IDs may refer to temporarily absent nodes.",
        example: "Navigate symbols nested within a file.",
        requires: &[],
        aliases: &["symbol tree", "hierarchy explorer", "outline"],
    }
    "ui.egui.recent_destinations@0.1.0" => "recent_destinations.rs" {
        binding: stringify!(use app_components::recent_destinations::RecentDestinations;),
        interface: "RecentDestinations<T>::record, remove, entries",
        name: "Recent destination list",
        purpose: "Keep unique most-recently activated destinations within a fixed maximum.",
        assumption: "The caller removes destinations that cease to exist.",
        example: "Show recently opened workspace files.",
        requires: &[],
        aliases: &["recent files", "MRU", "switcher history"],
    }
    "ui.egui.searchable_destinations@0.1.0" => "searchable_destinations.rs" {
        architecture: true,
        binding: stringify!(use app_components::searchable_destinations::SearchableDestinations;),
        interface: "SearchableDestinations::default().show(ui, id, &[Destination]) -> Option<u64>",
        name: "Keyboard destination search",
        purpose: "Filter destinations by title and location and navigate stable matches using focused arrow keys and Enter.",
        assumption: "Provide unique IDs; caller owns activation. Use a stable widget ID.",
        example: "Search and open a named workspace destination.",
        requires: &["ui.egui.destination_switcher@0.1.0", "ui.egui.selection_cursor@0.1.0"],
        aliases: &["quick navigation", "search recent files", "open destination"],
    }
    "ui.egui.selection_cursor@0.1.0" => "selection_cursor.rs" {
        binding: stringify!(use app_components::selection_cursor::SelectionCursor;),
        interface: "SelectionCursor::reconcile, move_next, move_previous, selected",
        name: "Stable keyboard result cursor",
        purpose: "Preserve identity across reordered results, fall back to the first available identity and clamp keyboard movement.",
        assumption: "Supply unique ordered IDs from the current visible results.",
        example: "Navigate filtered results without accidentally selecting a reordered item.",
        requires: &[],
        aliases: &["keyboard selection", "stable cursor", "result navigation"],
    }
    "ui.egui.shortcut_router@0.1.0" => "shortcut_router.rs" {
        binding: stringify!(use app_components::shortcut_router::shortcut_router;),
        interface: "shortcut_router(ctx, &[ShortcutAction], suspended) -> Option<u64>",
        name: "Scoped shortcut dispatch",
        purpose: "Consume the first matching enabled shortcut in caller precedence order, without dispatch while suspended.",
        assumption: "Keep shortcuts in host precedence order and suspend routing for modal or editing contexts that own input.",
        example: "Route global desktop keyboard actions.",
        requires: &[],
        aliases: &["keyboard accelerators", "command dispatch"],
    }
    "ui.egui.split_pane_handle@0.1.0" => "split_pane_handle.rs" {
        binding: stringify!(use app_components::split_pane_handle::split_pane_handle;),
        interface: "split_pane_handle(ui, id, WorkbenchTheme, SplitHandleSpec, &mut f32) -> SplitHandleResponse",
        name: "Accessible split-pane resize handle",
        purpose: "Render a draggable horizontal or vertical divider with keyboard arrow nudging, Shift coarse steps, Home/End bounds, double-click reset and clamping.",
        assumption: "Caller owns pane size and applies clamped updates to its layout.",
        example: "split_pane_handle(ui, id, theme, spec, &mut sidebar_width)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["resize handle", "splitter", "pane divider"],
    }
    "ui.egui.roving_focus_group@0.1.0" => "roving_focus_group.rs" {
        binding: stringify!(use app_components::roving_focus_group::RovingFocusGroup;),
        interface: "RovingFocusGroup::new, reconcile, set_active, step(enabled, RovingMove), is_tab_stop",
        name: "Roving focus group state",
        purpose: "Manage a single roving tab stop across enabled and disabled items with wrap-around navigation and no runtime modulo.",
        assumption: "Supply the current slice of item enabled flags each frame.",
        example: "let next = group.step(&enabled, RovingMove::Next);",
        requires: &[],
        aliases: &["roving tabindex", "arrow navigation", "focus group"],
    }
    "ui.egui.tab_bar_overflow@0.1.0" => "tab_bar_overflow.rs" {
        binding: stringify!(use app_components::tab_bar_overflow::TabBarState;),
        interface: "TabBarState::open, activate, set_pinned, close, close_others, close_right, split_visible_and_overflow",
        name: "Tab bar overflow and MRU state",
        purpose: "Track pinned tab grouping, MRU active fallback, close-others, close-right, dirty close guards and visible/overflow splitting.",
        assumption: "Use stable unique tab IDs and prompt the user when CloseTabOutcome::NeedsConfirm is returned.",
        example: "let outcome = tabs.close(active_id, false);",
        requires: &[],
        aliases: &["tab state", "pinned tabs", "MRU tab close"],
    }
}
