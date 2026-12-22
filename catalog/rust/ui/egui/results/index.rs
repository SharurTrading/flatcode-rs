modules! {
    "ui.egui.collection_editor@0.1.0" => "collection_editor.rs" {
        architecture: true,
        binding: stringify!(use app_components::collection_editor::CollectionEditor;),
        interface: "CollectionEditor<T> · show(ui, &mut rows, name, fields, validate) -> bool · editor.session: EditSession<T>",
        name: "Editable collection with draft inspector",
        purpose: "Filter, select, validate edits, reorder and confirm removal in a responsive list and detail view.",
        assumption: "Implement EditableRecord::id() -> u64 with unique stable IDs. Clone independent snapshots. PartialEq must be reflexive and cover every field apply replaces. Provide fields(ui, draft) and pure validate(row) -> Result<(), String>. Validate before insert. Check session.dirty() before closing.",
        example: "Use editor.show(ui, &mut parts, |p| &p.name, fields, validate_part) for the complete list and inspector. Use editor.session for model actions.",
        requires: &["data.edit_session@0.1.0", "ui.egui.search_field@0.1.0", "ui.egui.empty_state@0.1.0", "ui.egui.status_badge@0.1.0", "ui.egui.confirm_dialog@0.1.0", "ui.egui.form_dialog@0.1.0", "ui.egui.workbench_style@0.1.0", "ui.egui.workbench_palette@0.1.0"],
        aliases: &["editable list", "editable collection", "edit records", "list and detail editor", "editable inventory"],
    }
    "ui.egui.page_controls@0.1.0" => "page_controls.rs" {
        binding: stringify!(use app_components::page_controls::page_controls;),
        interface: "page_controls(ui, item_count, page_size: NonZeroUsize, &mut page_index) -> PageControlsResponse",
        name: "Page navigation",
        purpose: "Show a result count and previous and next controls with a clipped row range.",
        assumption: "The caller owns the zero-based index. Stale indices are clamped.",
        example: "Render rows from the returned range.",
        requires: &["data.page_range@0.1.0"],
        aliases: &["pagination buttons", "pager", "previous next"],
    }
    "ui.egui.record_browser@0.1.0" => "record_browser.rs" {
        architecture: true,
        binding: stringify!(use app_components::record_browser::RecordBrowser;),
        interface: "RecordBrowser::new(NonZeroUsize), selected(). Same module exports RecordIndex<T>::default(), replace(id, value, &text), remove(id), get(id), page(query, page, size)",
        name: "Search and inspect records in egui",
        purpose: "Browse ranked results beside a detail view.",
        assumption: "Stable u64 IDs. Reindex on replacement. Zero-based pages. In-memory UI-thread search.",
        example: "browser.show(ui, id, &orders, \"Orders\", |r| &r.name, |ui, id, row| action) -> Option<Action>",
        requires: &[
            "search.record_index@0.1.0", "ui.egui.search_field@0.1.0", "ui.egui.page_controls@0.1.0",
            "ui.egui.record_split_view@0.1.0", "ui.egui.inspector_panel@0.1.0", "ui.egui.empty_state@0.1.0",
        ],
        aliases: &["search records", "fast record search with details", "searchable master detail", "record explorer"],
    }
    "ui.egui.results_view@0.1.0" => "results_view.rs" {
        binding: stringify!(use app_components::results_view::results_view;),
        interface: "results_view(ui, id, items, labels, &mut state, matches, render_item)",
        name: "Searchable results view",
        purpose: "Combine search, filter tabs, pagination and an empty state with caller-defined matching and row rendering.",
        assumption: "Use a stable unique ID and keep ResultsState across frames.",
        example: "Browse a filtered list of projects.",
        requires: &[
            "ui.egui.filter_bar@0.1.0",
            "ui.egui.page_controls@0.1.0",
            "ui.egui.empty_state@0.1.0",
        ],
        aliases: &[
            "paginated list",
            "search results",
            "filterable table",
            "searchable list",
            "egui search pagination",
        ],
    }
    "ui.egui.query_revision@0.1.0" => "query_revision.rs" {
        binding: stringify!(use app_components::query_revision::QueryRevision;),
        interface: "QueryRevision<T>::start, complete, current",
        name: "Revision-scoped asynchronous query results",
        purpose: "Accept only the latest requested query's response, rejecting stale and duplicate completions.",
        assumption: "Caller submits fresh monotonically increasing query revisions and handles worker errors.",
        example: "Avoid stale asynchronous search results after a filter changes.",
        requires: &[],
        aliases: &["latest search results", "stale request guard"],
    }
    "ui.egui.search_result_groups@0.1.0" => "search_result_groups.rs" {
        binding: stringify!(use app_components::search_result_groups::search_result_groups;),
        interface: "search_result_groups(ui, &[SearchResultGroup]) -> Option<u64>",
        name: "Grouped searchable results presentation",
        purpose: "Render source-grouped result matches with labelled excerpts and emit a selected match identity.",
        assumption: "Caller owns ranked result computation; supply unique match IDs across groups.",
        example: "Browse document search matches grouped by file.",
        requires: &[],
        aliases: &["grouped search", "file matches", "search excerpts"],
    }
}
