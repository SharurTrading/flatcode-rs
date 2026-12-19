modules! {
    "ui.egui.job_monitor@0.1.0" => "job_monitor.rs" {
        architecture: true,
        binding: stringify!(use app_components::job_monitor::job_monitor;),
        interface: "Same module exports WorkStatus and JobBoard<K,T,P,R,E>::start(NonZeroUsize, process)? · submit(key,input), cancel(&key), status(&key) -> Option<Arc<WorkStatus>>, shutdown()",
        name: "Live job monitor",
        purpose: "Show progress and outcomes and cancel waiting jobs by key.",
        assumption: "Small history. Unique Ord + Hash + Debug keys until forget. Waiting limit excludes active. Display results/errors. Join waits for callbacks.",
        example: "job_monitor(ui, &board, title, percent) -> Option<T> returns cancelled input. Recover rejections with error.into_parts().",
        requires: &["backend.job_board@0.1.0", "ui.egui.status_badge@0.1.0", "ui.egui.progress_track@0.1.0", "ui.egui.empty_state@0.1.0"],
        aliases: &["egui background jobs", "job progress panel", "egui export queue", "live job monitor"],
    }
    "ui.egui.empty_state@0.1.0" => "empty_state.rs" {
        binding: stringify!(use app_components::empty_state::empty_state;),
        interface: "empty_state(ui, heading, detail, action_label)",
        name: "Empty state",
        purpose: "Show an empty list message and a next action.",
        assumption: "The caller decides when a list is empty and handles the action.",
        example: "Invite the user to add their first job.",
        requires: &[],
        aliases: &["no results", "blank slate", "empty list"],
    }
    "ui.egui.progress_track@0.1.0" => "progress_track.rs" {
        binding: stringify!(use app_components::progress_track::progress_track;),
        interface: "progress_track(ui, label, percent)",
        name: "Progress track",
        purpose: "Display progress in a compact egui control.",
        assumption: "The caller supplies progress. Rendering does not update job state.",
        example: "Show progress beside each row in a queue.",
        requires: &[],
        aliases: &["progress bar", "percentage complete", "job progress"],
    }
    "ui.egui.status_badge@0.1.0" => "status_badge.rs" {
        binding: stringify!(use app_components::status_badge::status_badge;),
        interface: "status_badge(ui, label, tone)",
        name: "Status badge",
        purpose: "Pair a short status label with a visual cue.",
        assumption: "Use text that conveys the state without relying on colour.",
        example: "Distinguish queued, running and failed jobs.",
        requires: &[],
        aliases: &["status pill", "state label", "status indicator"],
    }
    "ui.egui.workflow_steps@0.1.0" => "workflow_steps.rs" {
        binding: stringify!(use app_components::workflow_steps::workflow_steps;),
        interface: "workflow_steps(ui, &[WorkflowStep])",
        name: "Ordered workflow phase monitor",
        purpose: "Present each explicit phase state, explanatory text, and an aggregate completed count without implying failed work succeeded.",
        assumption: "Caller determines phase state and ordering.",
        example: "Monitor upload, processing and export workflow phases.",
        requires: &[],
        aliases: &["step progress", "task pipeline", "workflow status"],
    }
}
