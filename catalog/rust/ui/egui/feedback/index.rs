modules! {
    "ui.egui.empty_state@0.1.0" => "empty_state.rs" {
        interface: "empty_state(ui, heading, detail, action_label)",
        name: "Empty state",
        purpose: "Show an empty list message and a next action.",
        assumption: "The caller decides when a list is empty and handles the action.",
        example: "Invite the user to add their first job.",
        requires: &[],
        aliases: &["no results", "blank slate", "empty list"],
    }
    "ui.egui.progress_track@0.1.0" => "progress_track.rs" {
        interface: "progress_track(ui, label, percent)",
        name: "Progress track",
        purpose: "Display progress in a compact egui control.",
        assumption: "The caller supplies progress. Rendering does not update job state.",
        example: "Show progress beside each row in a queue.",
        requires: &[],
        aliases: &["progress bar", "percentage complete", "job progress"],
    }
    "ui.egui.status_badge@0.1.0" => "status_badge.rs" {
        interface: "status_badge(ui, label, tone)",
        name: "Status badge",
        purpose: "Pair a short status label with a visual cue.",
        assumption: "Use text that conveys the state without relying on colour.",
        example: "Distinguish queued, running and failed jobs.",
        requires: &[],
        aliases: &["status pill", "state label", "status indicator"],
    }
}
