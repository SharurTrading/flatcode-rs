modules! {
    "ui.egui.filter_bar@0.1.0" => "filter_bar.rs" {
        binding: stringify!(use app_components::filter_bar::filter_bar;),
        interface: "filter_bar(ui, id, search_label, labels, &mut FilterState) -> FilterBarResponse",
        name: "Search and filter bar",
        purpose: "Combine search input and filter tabs with a single change signal.",
        assumption: "Use a stable unique ID. The caller owns query and selection.",
        example: "Use changed() to refresh a list.",
        requires: &["ui.egui.search_field@0.1.0", "ui.egui.filter_tabs@0.1.0"],
        aliases: &["search toolbar", "category tabs", "query controls"],
    }
    "ui.egui.filter_tabs@0.1.0" => "filter_tabs.rs" {
        binding: stringify!(use app_components::filter_tabs::filter_tabs;),
        interface: "filter_tabs(ui, labels, selected)",
        name: "Filter tabs",
        purpose: "Switch between labelled filters while keeping selection in caller state.",
        assumption: "Provide a stable set of choices and handle filtering outside the widget.",
        example: "Switch between active and completed jobs.",
        requires: &[],
        aliases: &["segmented control", "tab bar", "filter buttons"],
    }
    "ui.egui.search_field@0.1.0" => "search_field.rs" {
        binding: stringify!(use app_components::search_field::search_field;),
        interface: "search_field(ui, id, label, query)",
        name: "Search field",
        purpose: "Edit a search query and clear it from a native egui field.",
        assumption: "The caller owns the query and performs filtering.",
        example: "Filter the job list as text changes.",
        requires: &[],
        aliases: &["search box", "clear search", "filter input", "text field"],
    }
    "ui.egui.active_filters@0.1.0" => "active_filters.rs" {
        binding: stringify!(use app_components::active_filters::active_filters;),
        interface: "active_filters(ui, &[ActiveFilter]) -> FilterRemoval",
        name: "Removable active filter chips",
        purpose: "Expose individual or all active filter removals without modifying query state.",
        assumption: "Caller supplies unique IDs and applies the returned removal.",
        example: "Remove active facets from a filtered desktop result list.",
        requires: &[],
        aliases: &["filter chips", "clear filters", "applied filters"],
    }
    "ui.egui.facet_counts@0.1.0" => "facet_counts.rs" {
        binding: stringify!(use app_components::facet_counts::facet_counts;),
        interface: "facet_counts(ui, &[FacetCount], &mut BTreeSet<u64>)",
        name: "Counted multi-facet filter",
        purpose: "Show selectable facets with caller-calculated counts, keep selected zero-count facets removable, and reconcile deleted facets.",
        assumption: "Supply unique facet IDs and counts calculated for the current query.",
        example: "Filter a result list by multiple tags with availability counts.",
        requires: &[],
        aliases: &["facet navigation", "filter counts", "search facets"],
    }
    "ui.egui.saved_filter_presets@0.1.0" => "saved_filter_presets.rs" {
        binding: stringify!(use app_components::saved_filter_presets::SavedFilterPresets;),
        interface: "SavedFilterPresets<T>::save, select, remove, matches_active",
        name: "Named query presets",
        purpose: "Retain named query snapshots, track active preset identity, and detect edits against the active preset.",
        assumption: "Use stable preset IDs and immutable snapshots of filter settings.",
        example: "Recall frequently used filtering settings.",
        requires: &[],
        aliases: &["saved searches", "filter presets", "named queries"],
    }
}
