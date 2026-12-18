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
}
