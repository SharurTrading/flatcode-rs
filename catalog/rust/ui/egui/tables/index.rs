modules! {
    "ui.egui.bulk_action_bar@0.1.0" => "bulk_action_bar.rs" {
        binding: stringify!(use app_components::bulk_action_bar::bulk_action_bar;),
        interface: "bulk_action_bar(ui, count, &[ToolbarAction]) -> BulkActionResponse",
        name: "Bulk selection action bar",
        purpose: "Present selected count, caller-defined actions and a clear-selection request.",
        assumption: "Supply the current selected count and handle action requests outside the toolbar.",
        example: "Offer bulk export and clear selection.",
        requires: &["ui.egui.action_toolbar@0.1.0"],
        aliases: &["selection toolbar", "bulk actions", "selected records"],
    }
    "ui.egui.inline_cell_editor@0.1.0" => "inline_cell_editor.rs" {
        binding: stringify!(use app_components::inline_cell_editor::inline_cell_editor;),
        interface: "inline_cell_editor(ui, id, &mut CellEditorState) -> CellEditorResponse",
        name: "Inline cell editor",
        purpose: "Edit a draft with keyboard commit and cancel requests while preserving host data.",
        assumption: "Create a session from an existing value and handle completion in the host.",
        example: "Edit a table cell without changing the record until commit.",
        requires: &[],
        aliases: &["cell edit", "inline editing", "editable table"],
    }
    "ui.egui.record_split_view@0.1.0" => "record_split_view.rs" {
        binding: stringify!(use app_components::record_split_view::record_split_view;),
        interface: "record_split_view(ui, id, RecordPane, list, detail) -> RecordSplitResponse<L, D>",
        name: "Responsive record split view",
        purpose: "Compose resizable list and detail panes and show the selected pane on narrow layouts.",
        assumption: "The host owns selection and supplies content slots.",
        example: "Inspect the selected database record alongside its table.",
        requires: &[],
        aliases: &["master detail", "split pane", "record inspector"],
    }
    "ui.egui.table_columns@0.1.0" => "table_columns.rs" {
        binding: stringify!(use app_components::table_columns::table_columns;),
        interface: "table_columns(ui, id, &[TableColumn], &mut TableColumns) -> bool",
        name: "Table column picker",
        purpose: "Choose visible columns using stable identifiers while retaining one visible column.",
        assumption: "Supply the complete set of unique column identities and positive widths.",
        example: "Hide an optional field in a table.",
        requires: &[],
        aliases: &["column visibility", "table columns", "column chooser"],
    }
    "ui.egui.table_selection@0.1.0" => "table_selection.rs" {
        binding: stringify!(use app_components::table_selection::TableSelection;),
        interface: "TableSelection::apply(&[u64], row, SelectionGesture)",
        name: "Identity-based table selection",
        purpose: "Apply replace, toggle and contiguous range selection against the current row order.",
        assumption: "Rows have stable unique IDs; the host decides when hidden rows remain selected.",
        example: "Shift-select contiguous records after sorting.",
        requires: &[],
        aliases: &["multi row selection", "shift selection", "table state"],
    }
    "ui.egui.table_sort@0.1.0" => "table_sort.rs" {
        binding: stringify!(use app_components::table_sort::table_sort_header;),
        interface: "table_sort_header(ui, column, label, width, &mut Option<TableSort>) -> bool",
        name: "Sortable table header",
        purpose: "Emit ascending, descending or unsorted intent with visible direction indication.",
        assumption: "The caller owns sorting and applies the requested order.",
        example: "Sort records by their displayed name.",
        requires: &[],
        aliases: &["sort header", "sort direction", "table sorting"],
    }
    "ui.egui.virtual_table@0.1.0" => "virtual_table.rs" {
        binding: stringify!(use app_components::virtual_table::virtual_table;),
        interface: "virtual_table(ui, id, &VirtualTableView, &mut Option<TableSort>, &mut TableSelection, cell) -> VirtualTableResponse",
        name: "Virtualized selectable table",
        purpose: "Render only viewport rows with fixed columns, sort intent and identity-based row selection.",
        assumption: "Use unique stable row and column IDs and a deterministic inexpensive cell text callback.",
        example: "Browse thousands of records without rendering offscreen rows.",
        requires: &["ui.egui.table_columns@0.1.0", "ui.egui.table_selection@0.1.0", "ui.egui.table_sort@0.1.0"],
        aliases: &["data grid", "virtual rows", "database table"],
    }
    "ui.egui.column_visibility@0.1.0" => "column_visibility.rs" {
        binding: stringify!(use app_components::column_visibility::column_visibility;),
        interface: "column_visibility(ui, &[ColumnChoice], &mut BTreeSet<u64>)",
        name: "Table visible column selection",
        purpose: "Reconcile available column IDs and lock required identity columns visible while allowing optional columns to be hidden.",
        assumption: "Supply unique complete column definitions and initialize visible optional columns as desired.",
        example: "Customize the columns visible in a record browser.",
        requires: &[],
        aliases: &["column chooser", "table preferences"],
    }
    "ui.egui.data_grid_toolbar@0.1.0" => "data_grid_toolbar.rs" {
        binding: stringify!(use app_components::data_grid_toolbar::data_grid_toolbar;),
        interface: "data_grid_toolbar(ui, id, WorkbenchTheme, &mut String, active_filters, &mut UiDensity, primary_label) -> Option<GridToolbarEvent>",
        name: "Compact data grid toolbar",
        purpose: "Combine search, active filter count badge, density toggle, column picker trigger and primary action in a wrapping row.",
        assumption: "Caller supplies a stable Id and owns query string, filter clearing, density state and column popup.",
        example: "data_grid_toolbar(ui, id, theme, &mut query, 2, &mut density, Some(\"New\"))",
        requires: &["ui.egui.theme_tokens@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["table toolbar", "grid header bar", "density switcher"],
    }
    "ui.egui.tree_grid_row@0.1.0" => "tree_grid_row.rs" {
        binding: stringify!(use app_components::tree_grid_row::tree_grid_row;),
        interface: "tree_grid_row(ui, id, WorkbenchTheme, TreeGridRowSpec) -> Option<TreeRowEvent>",
        name: "Accessible tree-grid row",
        purpose: "Render an indented tree-table row with disclosure chevron, Left/Right keyboard expand/collapse, active selection fill, TreeItem role and trailing badge.",
        assumption: "Caller owns expansion and selection sets and supplies flattened visible nodes in order.",
        example: "tree_grid_row(ui, id, theme, spec)",
        requires: &["ui.egui.theme_tokens@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["tree row", "hierarchical table row", "expandable row"],
    }
    "ui.egui.pagination_bar@0.1.0" => "pagination_bar.rs" {
        binding: stringify!(use app_components::pagination_bar::pagination_bar;),
        interface: "pagination_bar(ui, id, WorkbenchTheme, PaginationState, &[usize]) -> Option<PaginationEvent>",
        name: "Footer pagination bar",
        purpose: "Display compact range summary, First/Prev/Next/Last buttons disabled at boundaries and optional page-size selector with narrow wrapping.",
        assumption: "Caller owns page index and page size and resets or clamps page after changing page size.",
        example: "pagination_bar(ui, id, theme, state, &[25, 50, 100])",
        requires: &["ui.egui.theme_tokens@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["pagination", "table footer", "page navigation"],
    }
}
