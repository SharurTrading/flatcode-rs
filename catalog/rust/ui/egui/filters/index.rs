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
}
