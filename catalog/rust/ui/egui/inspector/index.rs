modules! {
    "ui.egui.activity_timeline@0.1.0" => "activity_timeline.rs" {
        binding: stringify!(use app_components::activity_timeline::activity_timeline;),
        interface: "activity_timeline(ui, &[ActivityEntry])",
        name: "Contextual activity timeline",
        purpose: "Present caller-supplied chronological activity with text, time labels and emphasis.",
        assumption: "The host orders entries and formats their times.",
        example: "Show recent workspace changes.",
        requires: &[],
        aliases: &["history", "event timeline", "recent activity"],
    }
    "ui.egui.inspector_notice@0.1.0" => "inspector_notice.rs" {
        binding: stringify!(use app_components::inspector_notice::inspector_notice;),
        interface: "inspector_notice(ui, title, detail, NoticeTone)",
        name: "Contextual inspector notice",
        purpose: "Present informational, attention or error notices with wrapping text and a semantic outline.",
        assumption: "Supply text describing the state independently of color.",
        example: "Explain why a detail needs attention.",
        requires: &[],
        aliases: &["alert", "callout", "contextual warning"],
    }
    "ui.egui.inspector_panel@0.1.0" => "inspector_panel.rs" {
        binding: stringify!(use app_components::inspector_panel::inspector_panel;),
        interface: "inspector_panel(ui, title, content) -> InspectorResponse<R>",
        name: "Scrollable detail inspector",
        purpose: "Show a contextual heading and close action above the host content slot.",
        assumption: "The host handles the close request and owns inspector data.",
        example: "Inspect a selected document.",
        requires: &["ui.egui.workbench_icon@0.1.0"],
        aliases: &["right pane", "detail sidebar", "property inspector"],
    }
    "ui.egui.property_list@0.1.0" => "property_list.rs" {
        binding: stringify!(use app_components::property_list::property_list;),
        interface: "property_list(ui, &[InspectorProperty])",
        name: "Inspector property list",
        purpose: "Display read-only selectable values, preserving wrapping and optional monospace presentation.",
        assumption: "The host supplies labels and value strings.",
        example: "Inspect paths, identifiers and state in a detail pane.",
        requires: &[],
        aliases: &["key value", "inspector details", "metadata properties"],
    }
    "ui.egui.change_review@0.1.0" => "change_review.rs" {
        binding: stringify!(use app_components::change_review::change_review;),
        interface: "change_review(ui, &[ReviewChange], &mut BTreeSet<u64>)",
        name: "Selectable change review",
        purpose: "Render individual proposed changes with explicit inclusion, maintaining only IDs present in the current batch.",
        assumption: "Supply unique change IDs and stage only returned included IDs in the host.",
        example: "Select edits to apply from a proposed change set.",
        requires: &[],
        aliases: &["review hunks", "staging changes", "select changes"],
    }
    "ui.egui.comparison_fields@0.1.0" => "comparison_fields.rs" {
        architecture: true,
        binding: stringify!(use app_components::comparison_fields::ComparisonFields;),
        interface: "ComparisonFields::default().show(ui, &[ComparedProperty])",
        name: "Filterable field differences",
        purpose: "Combine field name and value search with a changed-only toggle for inspecting revisions.",
        assumption: "Pass fields aligned by the caller and already formatted as display text.",
        example: "Investigate changes in a record snapshot.",
        requires: &["ui.egui.property_comparison@0.1.0"],
        aliases: &["filter diff", "change inspector"],
    }
    "ui.egui.diagnostic_browser@0.1.0" => "diagnostic_browser.rs" {
        binding: stringify!(use app_components::diagnostic_browser::DiagnosticBrowser;),
        interface: "DiagnosticBrowser::default().show(ui, &[Diagnostic]) -> Option<u64>",
        name: "Searchable diagnostics inspector",
        purpose: "Filter diagnostics by severity and search across message and location; emit an activation request.",
        assumption: "Supply stable unique IDs and caller-formatted locations.",
        example: "Inspect warnings and errors across a project.",
        requires: &[],
        aliases: &["problems panel", "diagnostic search", "errors warnings"],
    }
    "ui.egui.filtered_activity@0.1.0" => "filtered_activity.rs" {
        architecture: true,
        binding: stringify!(use app_components::filtered_activity::FilteredActivity;),
        interface: "FilteredActivity::default().show(ui, &[ActivityEntry])",
        name: "Searchable activity history",
        purpose: "Search chronological activity across time, title and detail while preserving input order.",
        assumption: "Host orders and formats activity entries.",
        example: "Review a project's history by keyword.",
        requires: &["ui.egui.activity_timeline@0.1.0"],
        aliases: &["event search", "history panel"],
    }
    "ui.egui.pinned_inspection@0.1.0" => "pinned_inspection.rs" {
        binding: stringify!(use app_components::pinned_inspection::PinnedInspection;),
        interface: "PinnedInspection::follow, pin, unpin, current",
        name: "Pinned inspector target",
        purpose: "Keep a selected inspection identity pinned while live selection changes; clear stale identities on reconciliation.",
        assumption: "Supply the complete valid identity set as records change.",
        example: "Keep a particular object visible while navigating other records.",
        requires: &[],
        aliases: &["pin inspector", "locked detail panel"],
    }
    "ui.egui.pinned_inspector@0.1.0" => "pinned_inspector.rs" {
        architecture: true,
        binding: stringify!(use app_components::pinned_inspector::pinned_inspector;),
        interface: "pinned_inspector(ui, &mut PinnedInspection, title, content) -> Option<R>",
        name: "Pinnable detail inspector",
        purpose: "Expose pin/unpin and a content slot for the current reconciled target, keeping context independent of external selection.",
        assumption: "Call follow and reconcile before rendering; caller resolves target IDs.",
        example: "Inspect a fixed record while browsing its neighbors.",
        requires: &["ui.egui.pinned_inspection@0.1.0"],
        aliases: &["pinned details", "inspector pin controls"],
    }
    "ui.egui.property_comparison@0.1.0" => "property_comparison.rs" {
        binding: stringify!(use app_components::property_comparison::property_comparison;),
        interface: "property_comparison(ui, &[ComparedProperty], changed_only)",
        name: "Before and after property comparison",
        purpose: "Compare ordered optional property values in a stacked narrow-pane layout; optionally omit unchanged values.",
        assumption: "The host supplies aligned labels and values; None means absent.",
        example: "Inspect changes made by an edit.",
        requires: &[],
        aliases: &["field diff", "property changes", "before after"],
    }
    "ui.egui.searchable_properties@0.1.0" => "searchable_properties.rs" {
        binding: stringify!(use app_components::searchable_properties::SearchableProperties;),
        interface: "SearchableProperties::default().show(ui, &[InspectorProperty])",
        name: "Filterable property inspector",
        purpose: "Filter read-only properties by name or value with a wrapping theme-aware layout.",
        assumption: "Supply formatted read-only property values.",
        example: "Find a specific setting or path in a metadata inspector.",
        requires: &["ui.egui.property_list@0.1.0"],
        aliases: &["property search", "metadata filter"],
    }
    "ui.egui.selection_properties@0.1.0" => "selection_properties.rs" {
        binding: stringify!(use app_components::selection_properties::selection_properties;),
        interface: "selection_properties(ui, &[SelectedProperty])",
        name: "Multi-selection property inspector",
        purpose: "Distinguish common values, absent values and mixed fields across a selection.",
        assumption: "Supply a value for each selected record; empty slices indicate no selection.",
        example: "Inspect shared attributes across several selected items.",
        requires: &[],
        aliases: &["mixed value", "multi edit inspector"],
    }
    "ui.egui.diff_field_card@0.1.0" => "diff_field_card.rs" {
        binding: stringify!(use app_components::diff_field_card::diff_field_card;),
        interface: "diff_field_card(ui, id, WorkbenchTheme, DiffFieldSpec) -> Option<DiffChoice>",
        name: "Field conflict resolution card",
        purpose: "Display optional Base, Local and Remote values side-by-side when wide or stacked when narrow with explicit Keep Local and Keep Remote controls.",
        assumption: "Caller owns conflict resolution state and updates selected when a choice is emitted.",
        example: "diff_field_card(ui, id, theme, spec)",
        requires: &["ui.egui.workbench_palette@0.1.0"],
        aliases: &["conflict card", "merge field diff", "keep local remote"],
    }
}
