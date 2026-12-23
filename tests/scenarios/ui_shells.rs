//! Interactive regression cases for composed desktop workspace shells.

use crate::{
    action_toolbar::{ActionEmphasis, ToolbarAction},
    activity_strip::ActivityItem,
    dashboard_shell::{DashboardSlots, DashboardState, DashboardView, dashboard_shell},
    data_explorer_shell::{
        DataExplorerSlots, DataExplorerState, DataExplorerView, ExplorerLoad, data_explorer_shell,
    },
    data_grid_toolbar::GridToolbarEvent,
    diagnostic_browser::{Diagnostic, DiagnosticSeverity},
    diagnostics_workspace::DiagnosticsWorkspace,
    error_banner::ErrorBannerEvent,
    import_review_shell::{ImportReviewState, ImportReviewView, import_review_shell},
    master_detail_shell::{
        MasterDetailLoad, MasterDetailSlots, MasterDetailState, MasterDetailView,
        master_detail_shell,
    },
    reconciliation_shell::{
        ReconciliationSlots, ReconciliationState, ReconciliationView, reconciliation_shell,
    },
    record_split_view::RecordPane,
    search_workspace_shell::{
        SearchQueryEvent, SearchResultsState, SearchWorkspaceSlots, SearchWorkspaceState,
        SearchWorkspaceView, search_workspace_shell,
    },
    segmented_control::SegmentOption,
    settings_shell::{SettingsCategory, SettingsShellState, settings_shell},
    status_line::{StatusLevel, StatusLine},
    theme_tokens::UiDensity,
    tool_console::{ConsoleLine, ConsoleTone},
    tree_explorer_shell::{
        TreeExplorerSlots, TreeExplorerState, TreeExplorerView, tree_explorer_shell,
    },
    workflow_steps::{StepState, WorkflowStep},
};
use eframe::egui::{
    Context, Event, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, Ui, vec2,
};

const STATUS: StatusLine<'_> = StatusLine {
    label: "Up to date",
    level: StatusLevel::Healthy,
    context: "Workspace",
    metadata: "",
};

struct Desktop {
    context: Context,
    width: f32,
    text: Vec<(String, Pos2)>,
}

impl Desktop {
    fn new(width: f32) -> Self {
        Self {
            context: Context::default(),
            width,
            text: Vec::new(),
        }
    }

    fn frame<R: Default>(&mut self, events: Vec<Event>, mut render: impl FnMut(&mut Ui) -> R) -> R {
        let mut response = R::default();
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.width, 800.0))),
                events,
                ..Default::default()
            },
            |ui| response = render(ui),
        );
        self.text = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                Shape::Text(text) => {
                    let center = Rect::from_min_size(text.pos, text.galley.size()).center();
                    shape
                        .clip_rect
                        .contains(center)
                        .then(|| (text.galley.text().to_owned(), center))
                }
                _ => None,
            })
            .collect();
        output.textures_delta.clear();
        response
    }

    fn has_text(&self, label: &str) -> bool {
        self.text.iter().any(|(text, _)| text == label)
    }

    fn click<R: Default>(&mut self, label: &str, mut render: impl FnMut(&mut Ui) -> R) -> R {
        let position = self
            .text
            .iter()
            .find_map(|(text, center)| (text == label).then_some(*center));
        assert!(position.is_some(), "Missing visible text: {label}");
        let position = position.unwrap_or_default();
        let button = |pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(
            vec![Event::PointerMoved(position), button(true)],
            &mut render,
        );
        self.frame(vec![button(false)], render)
    }
}

fn key(key: Key) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::NONE,
    }
}

const FILTERS: [SegmentOption<'_>; 2] = [
    SegmentOption {
        id: 1,
        label: "All records",
        enabled: true,
    },
    SegmentOption {
        id: 2,
        label: "Flagged",
        enabled: true,
    },
];

#[test]
fn master_detail_shell_filter_and_narrow_pane_actions_preserve_host_selection() {
    let mut desktop = Desktop::new(1050.0);
    let mut state = MasterDetailState {
        active_filter: 1,
        ..Default::default()
    };
    let render = |ui: &mut Ui, state: &mut MasterDetailState, load| {
        master_detail_shell(
            ui,
            Id::unique("master"),
            state,
            &MasterDetailView {
                filters: &FILTERS,
                load,
                tasks: &[],
                status: STATUS,
            },
            MasterDetailSlots {
                chrome_actions: |_: &mut Ui| {},
                list: |ui: &mut Ui| {
                    ui.label("Record list");
                },
                detail: |ui: &mut Ui| {
                    ui.label("Selected record 42");
                },
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, MasterDetailLoad::Ready));
    let event = desktop.click("Flagged", |ui| {
        render(ui, &mut state, MasterDetailLoad::Ready)
    });
    assert_eq!(event.filter_changed, Some(2));
    assert_eq!(state.active_filter, 2);
    assert!(desktop.has_text("Record list"));
    assert!(desktop.has_text("Selected record 42"));

    desktop.width = 600.0;
    desktop.frame(vec![], |ui| render(ui, &mut state, MasterDetailLoad::Ready));
    let event = desktop.click("Detail", |ui| {
        render(ui, &mut state, MasterDetailLoad::Ready)
    });
    assert_eq!(event.filter_changed, None);
    assert_eq!(state.narrow_pane, RecordPane::Detail);
    assert!(desktop.has_text("Selected record 42"));
    assert!(!desktop.has_text("Record list"));
    assert_eq!(state.active_filter, 2);

    let failed = MasterDetailLoad::Error {
        summary: "Fetch failed",
        detail: None,
        can_retry: true,
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, failed));
    assert!(!desktop.has_text("Selected record 42"));
    let event = desktop.click("Retry", |ui| render(ui, &mut state, failed));
    assert_eq!(event.error, Some(ErrorBannerEvent::Retry));
    desktop.frame(vec![], |ui| render(ui, &mut state, MasterDetailLoad::Ready));
    assert!(desktop.has_text("Selected record 42"));
}

#[test]
fn dashboard_shell_routes_timeframe_and_cancel_to_distinct_host_ids() {
    let mut desktop = Desktop::new(1100.0);
    let mut state = DashboardState {
        timeframe: 7,
        ..Default::default()
    };
    let timeframes = [
        SegmentOption {
            id: 7,
            label: "7 days",
            enabled: true,
        },
        SegmentOption {
            id: 30,
            label: "30 days",
            enabled: true,
        },
    ];
    let tasks = [
        ActivityItem {
            id: 91,
            label: "Refresh",
            percent: Some(20),
            cancellable: true,
        },
        ActivityItem {
            id: 92,
            label: "Export",
            percent: None,
            cancellable: false,
        },
    ];
    let render = |ui: &mut Ui, state: &mut DashboardState, tasks: &[ActivityItem<'_>]| {
        dashboard_shell(
            ui,
            Id::unique("dashboard"),
            state,
            &DashboardView {
                timeframes: &timeframes,
                metrics: &[],
                error: None,
                tasks,
                status: STATUS,
            },
            DashboardSlots {
                chrome_actions: |_: &mut Ui| {},
                primary_visual: |ui: &mut Ui| {
                    ui.label("Revenue");
                },
                secondary_visual: |ui: &mut Ui| {
                    ui.label("Expenses");
                },
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, &tasks));
    let change = desktop.click("30 days", |ui| render(ui, &mut state, &tasks));
    assert_eq!(change.timeframe_changed, Some(30));
    assert_eq!(state.timeframe, 30);
    assert_eq!(change.cancel_task, None);
    let cancel = desktop.click("Cancel", |ui| render(ui, &mut state, &tasks));
    assert_eq!(cancel.cancel_task, Some(91));
    assert_eq!(cancel.timeframe_changed, None);
    desktop.frame(vec![], |ui| render(ui, &mut state, &tasks[1..]));
    assert!(!desktop.has_text("Cancel"));
    assert!(desktop.has_text("Revenue") && desktop.has_text("Expenses"));
    assert_eq!(state.timeframe, 30);
}

#[test]
fn data_explorer_shell_density_query_and_bulk_clear_are_independent_host_operations() {
    let mut desktop = Desktop::new(1100.0);
    let mut state = DataExplorerState::default();
    let actions = [ToolbarAction {
        id: 55,
        label: "Archive",
        hint: "",
        enabled: true,
        emphasis: ActionEmphasis::Normal,
    }];
    let render = |ui: &mut Ui, state: &mut DataExplorerState, selected_count, load| {
        data_explorer_shell(
            ui,
            Id::unique("explorer"),
            state,
            &DataExplorerView {
                active_filters: 2,
                selected_count,
                bulk_actions: &actions,
                primary_action: Some("Add item"),
                inspector_title: "Details",
                load,
                status: STATUS,
            },
            DataExplorerSlots {
                table: |ui: &mut Ui| {
                    ui.label("Matching rows");
                },
                inspector: |_: &mut Ui| {},
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, 3, ExplorerLoad::Ready));
    let density = desktop.click("Comfortable", |ui| {
        render(ui, &mut state, 3, ExplorerLoad::Ready)
    });
    assert_eq!(
        density.toolbar,
        Some(GridToolbarEvent::DensityChanged(UiDensity::Compact))
    );
    assert_eq!(state.density, UiDensity::Compact);
    assert_eq!(density.bulk.action, None);
    desktop.click("Search…", |ui| {
        render(ui, &mut state, 3, ExplorerLoad::Ready)
    });
    let query = desktop.frame(vec![Event::Text("oak".to_owned())], |ui| {
        render(ui, &mut state, 3, ExplorerLoad::Ready)
    });
    assert_eq!(query.toolbar, Some(GridToolbarEvent::QueryChanged));
    assert_eq!(state.query, "oak");
    let archive = desktop.click("Archive", |ui| {
        render(ui, &mut state, 3, ExplorerLoad::Ready)
    });
    assert_eq!(archive.bulk.action, Some(55));
    assert!(!archive.bulk.clear);
    let clear = desktop.click("Clear selection", |ui| {
        render(ui, &mut state, 3, ExplorerLoad::Ready)
    });
    assert!(clear.bulk.clear);
    assert_eq!(clear.bulk.action, None);
    let after = desktop.frame(vec![], |ui| render(ui, &mut state, 0, ExplorerLoad::Ready));
    assert!(!desktop.has_text("Archive"));
    assert!(desktop.has_text("Matching rows"));
    assert_eq!(after.bulk.action, None);
    assert_eq!(state.query, "oak");
}

#[test]
fn reconciliation_shell_blocks_pointer_commit_until_host_resolves_conflicts() {
    let mut desktop = Desktop::new(1050.0);
    let mut state = ReconciliationState {
        filter: 1,
        ..Default::default()
    };
    let render = |ui: &mut Ui, state: &mut ReconciliationState, unresolved_conflicts| {
        reconciliation_shell(
            ui,
            Id::unique("merge"),
            state,
            &ReconciliationView {
                filters: &FILTERS,
                unresolved_conflicts,
                status: STATUS,
            },
            ReconciliationSlots {
                list: |ui: &mut Ui| {
                    ui.label("Changed rows");
                },
                detail: |ui: &mut Ui| {
                    ui.label("Incoming revision");
                },
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, 2));
    assert!(
        !desktop
            .click("2 conflict(s) left", |ui| render(ui, &mut state, 2))
            .commit
    );
    let change = desktop.click("Flagged", |ui| render(ui, &mut state, 2));
    assert_eq!(change.filter_changed, Some(2));
    assert!(!change.commit);
    desktop.width = 600.0;
    desktop.frame(vec![], |ui| render(ui, &mut state, 1));
    assert!(
        !desktop
            .click("1 conflict(s) left", |ui| render(ui, &mut state, 1))
            .commit
    );
    desktop.click("Detail", |ui| render(ui, &mut state, 1));
    assert!(desktop.has_text("Incoming revision"));
    assert!(!desktop.has_text("Changed rows"));
    desktop.frame(vec![], |ui| render(ui, &mut state, 0));
    assert!(
        desktop
            .click("Apply merge", |ui| render(ui, &mut state, 0))
            .commit
    );
    assert_eq!(state.filter, 2);
    assert_eq!(state.narrow_pane, RecordPane::Detail);
}

#[test]
fn import_review_shell_retry_does_not_commit_until_validation_succeeds() {
    let mut desktop = Desktop::new(1050.0);
    let mut state = ImportReviewState::default();
    let render = |ui: &mut Ui, state: &mut ImportReviewState, valid| {
        let steps = [
            WorkflowStep {
                label: "Read CSV",
                state: StepState::Complete,
                detail: "",
            },
            WorkflowStep {
                label: "Validate",
                state: if valid {
                    StepState::Complete
                } else {
                    StepState::Failed
                },
                detail: "",
            },
        ];
        import_review_shell(
            ui,
            Id::unique("import"),
            state,
            &ImportReviewView {
                steps: &steps,
                can_commit: valid,
                commit_label: "Import rows",
                error: (!valid).then_some(("Invalid price", Some("Row 23"))),
                status: STATUS,
            },
            |ui| {
                ui.label("Quarantine preview");
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, false));
    assert!(desktop.has_text("1 of 2 complete"));
    assert!(
        !desktop
            .click("Import rows", |ui| render(ui, &mut state, false))
            .commit
    );
    let retry = desktop.click("Retry", |ui| render(ui, &mut state, false));
    assert_eq!(retry.error, Some(ErrorBannerEvent::Retry));
    assert!(!retry.cancel && !retry.commit);
    assert!(desktop.has_text("Quarantine preview"));
    desktop.frame(vec![], |ui| render(ui, &mut state, true));
    assert!(desktop.has_text("2 of 2 complete"));
    assert!(!desktop.has_text("Retry"));
    let commit = desktop.click("Import rows", |ui| render(ui, &mut state, true));
    assert!(commit.commit);
    assert_eq!(commit.error, None);
    assert!(!commit.cancel);
}

#[test]
fn settings_shell_category_filter_and_discard_preserve_navigation_across_resize() {
    let mut desktop = Desktop::new(1050.0);
    let mut state = SettingsShellState {
        active_category: 1,
        ..Default::default()
    };
    let categories = [
        SettingsCategory {
            id: 1,
            label: "Appearance",
            modified_count: 0,
        },
        SettingsCategory {
            id: 2,
            label: "Keyboard",
            modified_count: 2,
        },
    ];
    let render = |ui: &mut Ui, state: &mut SettingsShellState, unsaved| {
        settings_shell(
            ui,
            Id::unique("settings"),
            state,
            &categories,
            unsaved,
            STATUS,
            |ui| {
                ui.label("Settings rows");
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, 2));
    let category = desktop.click("Keyboard (2)", |ui| render(ui, &mut state, 2));
    assert_eq!(category.category_changed, Some(2));
    assert_eq!(state.active_category, 2);
    desktop.click("Modified", |ui| render(ui, &mut state, 2));
    assert!(state.modified_only);
    desktop.click("Search settings…", |ui| render(ui, &mut state, 2));
    desktop.frame(vec![Event::Text("shortcut".to_owned())], |ui| {
        render(ui, &mut state, 2)
    });
    assert_eq!(state.query, "shortcut");

    desktop.width = 620.0;
    desktop.frame(vec![], |ui| render(ui, &mut state, 2));
    assert!(desktop.has_text("Keyboard (2)"));
    let discard = desktop.click("Discard", |ui| render(ui, &mut state, 2));
    assert!(discard.discard && !discard.save);
    desktop.frame(vec![], |ui| render(ui, &mut state, 0));
    assert!(!desktop.has_text("Discard") && !desktop.has_text("Save"));
    assert!(desktop.has_text("Up to date"));
    assert_eq!(state.active_category, 2);
    assert_eq!(state.query, "shortcut");
    assert!(state.modified_only);
}

#[test]
fn tree_explorer_shell_drawer_toggle_keeps_editor_and_respects_host_availability() {
    let mut desktop = Desktop::new(1050.0);
    let mut state = TreeExplorerState::default();
    let render = |ui: &mut Ui, state: &mut TreeExplorerState, drawer_enabled| {
        tree_explorer_shell(
            ui,
            Id::unique("tree"),
            state,
            &TreeExplorerView {
                sidebar_title: "Explorer",
                drawer_enabled,
                status: STATUS,
            },
            TreeExplorerSlots {
                sidebar: |ui: &mut Ui| {
                    ui.label("Source tree");
                },
                main: |ui: &mut Ui| {
                    ui.label("Edited document");
                },
                drawer: |ui: &mut Ui| {
                    ui.label("Terminal contents");
                },
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, true));
    desktop.frame(vec![key(Key::Tab)], |ui| render(ui, &mut state, true));
    desktop.frame(vec![key(Key::Tab)], |ui| render(ui, &mut state, true));
    let response = desktop.frame(vec![key(Key::Enter)], |ui| render(ui, &mut state, true));
    assert!(response.drawer_toggled);
    assert!(state.drawer_open);
    assert!(desktop.has_text("Terminal contents"));
    assert!(desktop.has_text("Edited document"));
    assert!(desktop.has_text("Source tree"));
    desktop.frame(vec![], |ui| render(ui, &mut state, false));
    assert!(!desktop.has_text("Terminal contents"));
    assert!(desktop.has_text("Edited document"));
    desktop.frame(vec![], |ui| render(ui, &mut state, true));
    assert!(desktop.has_text("Terminal contents"));
}

#[test]
fn search_workspace_shell_query_submission_and_retry_keep_preview_and_filter_state() {
    let mut desktop = Desktop::new(1100.0);
    let mut state = SearchWorkspaceState::default();
    let mut query = String::new();
    let render =
        |ui: &mut Ui, state: &mut SearchWorkspaceState, query: &mut String, results_state| {
            search_workspace_shell(
                ui,
                Id::unique("search"),
                state,
                query,
                &SearchWorkspaceView {
                    placeholder: "Find documents",
                    facets_title: "Filters",
                    preview_enabled: true,
                    results_state,
                    status: STATUS,
                },
                SearchWorkspaceSlots {
                    facets: |ui: &mut Ui| {
                        ui.label("File categories");
                    },
                    results: |ui: &mut Ui| {
                        ui.label("Matching documents");
                    },
                    preview: |ui: &mut Ui| {
                        ui.label("Document preview");
                    },
                },
            )
        };
    desktop.frame(vec![], |ui| {
        render(ui, &mut state, &mut query, SearchResultsState::Ready)
    });
    desktop.click("Find documents", |ui| {
        render(ui, &mut state, &mut query, SearchResultsState::Ready)
    });
    let change = desktop.frame(vec![Event::Text("invoice".to_owned())], |ui| {
        render(ui, &mut state, &mut query, SearchResultsState::Ready)
    });
    assert_eq!(change.query_event, Some(SearchQueryEvent::Changed));
    let submit = desktop.frame(vec![key(Key::Enter)], |ui| {
        render(ui, &mut state, &mut query, SearchResultsState::Ready)
    });
    assert_eq!(submit.query_event, Some(SearchQueryEvent::Submitted));
    desktop.frame(vec![], |ui| {
        render(
            ui,
            &mut state,
            &mut query,
            SearchResultsState::Loading { rows: 3 },
        )
    });
    assert!(!desktop.has_text("Matching documents"));
    let failed = SearchResultsState::Error {
        summary: "Search unavailable",
        detail: None,
        can_retry: true,
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, &mut query, failed));
    let retry = desktop.click("Retry", |ui| render(ui, &mut state, &mut query, failed));
    assert_eq!(retry.error_action, Some(ErrorBannerEvent::Retry));
    assert_eq!(retry.query_event, None);
    assert_eq!(query, "invoice");
    desktop.frame(vec![], |ui| {
        render(ui, &mut state, &mut query, SearchResultsState::Ready)
    });
    assert!(desktop.has_text("Matching documents"));
    assert!(desktop.has_text("Document preview"));
    assert!(desktop.has_text("File categories"));
}

#[test]
fn data_explorer_shell_recovers_empty_results_without_losing_inspector_across_viewports() {
    let mut desktop = Desktop::new(1100.0);
    let mut state = DataExplorerState {
        query: "unmatched".to_owned(),
        ..Default::default()
    };
    let render = |ui: &mut Ui, state: &mut DataExplorerState, load| {
        data_explorer_shell(
            ui,
            Id::unique("inspector"),
            state,
            &DataExplorerView {
                active_filters: 0,
                selected_count: 0,
                bulk_actions: &[],
                primary_action: None,
                inspector_title: "Details",
                load,
                status: STATUS,
            },
            DataExplorerSlots {
                table: |ui: &mut Ui| {
                    ui.label("Recovered rows");
                },
                inspector: |ui: &mut Ui| {
                    ui.label("Record metadata");
                },
            },
        )
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, ExplorerLoad::Ready));
    desktop.frame(vec![key(Key::Tab)], |ui| {
        render(ui, &mut state, ExplorerLoad::Ready)
    });
    desktop.frame(vec![key(Key::Enter)], |ui| {
        render(ui, &mut state, ExplorerLoad::Ready)
    });
    assert!(state.inspector_open);
    assert!(desktop.has_text("Record metadata"));

    let empty = ExplorerLoad::Empty {
        heading: "Nothing found",
        detail: "Try another query",
        action: Some("Reset search"),
    };
    desktop.frame(vec![], |ui| render(ui, &mut state, empty));
    assert!(!desktop.has_text("Recovered rows"));
    let recover = desktop.click("Reset search", |ui| render(ui, &mut state, empty));
    assert!(recover.empty_action);
    assert_eq!(recover.toolbar, None);
    assert_eq!(state.query, "unmatched");
    state.query.clear();
    desktop.frame(vec![], |ui| render(ui, &mut state, ExplorerLoad::Ready));
    assert!(desktop.has_text("Recovered rows") && desktop.has_text("Record metadata"));

    desktop.width = 650.0;
    desktop.frame(vec![], |ui| render(ui, &mut state, ExplorerLoad::Ready));
    desktop.frame(vec![], |ui| render(ui, &mut state, ExplorerLoad::Ready));
    assert!(desktop.has_text("Record metadata"));
    desktop.frame(vec![key(Key::Escape)], |ui| {
        render(ui, &mut state, ExplorerLoad::Ready)
    });
    assert!(!state.inspector_open);
    desktop.frame(vec![], |ui| render(ui, &mut state, ExplorerLoad::Ready));
    assert!(desktop.has_text("Recovered rows"));
    assert!(!desktop.has_text("Record metadata"));
}

#[test]
fn diagnostics_workspace_drawer_retains_problem_filter_and_editor_output_across_tool_switch() {
    let mut desktop = Desktop::new(1050.0);
    let mut workspace = DiagnosticsWorkspace::default();
    let diagnostics = [
        Diagnostic {
            id: 22,
            severity: DiagnosticSeverity::Error,
            location: "app.rs:4",
            message: "Invalid type",
        },
        Diagnostic {
            id: 23,
            severity: DiagnosticSeverity::Warning,
            location: "style.rs:7",
            message: "Unused symbol",
        },
    ];
    let output = [ConsoleLine {
        source: "Build",
        message: "Build output",
        tone: ConsoleTone::Output,
    }];
    let render = |ui: &mut Ui, workspace: &mut DiagnosticsWorkspace, open| {
        let response = workspace.show(
            ui,
            Id::unique("diagnostics"),
            &diagnostics,
            &output,
            open,
            |ui| {
                ui.label("Editor");
                42
            },
        );
        (response.diagnostic, response.main)
    };
    desktop.frame(vec![], |ui| render(ui, &mut workspace, true));
    desktop.click("Filter diagnostics", |ui| render(ui, &mut workspace, true));
    desktop.frame(vec![Event::Text("style.rs".to_owned())], |ui| {
        render(ui, &mut workspace, true)
    });
    assert!(!desktop.has_text("Invalid type"));
    assert!(desktop.has_text("Unused symbol"));
    assert_eq!(
        desktop.click("Unused symbol", |ui| render(ui, &mut workspace, true)),
        (Some(23), 42)
    );
    assert_eq!(
        desktop.click("Output", |ui| render(ui, &mut workspace, true)),
        (None, 42)
    );
    assert!(desktop.has_text("Build output"));
    assert!(!desktop.has_text("Unused symbol"));
    assert_eq!(
        desktop.frame(vec![], |ui| render(ui, &mut workspace, false)),
        (None, 42)
    );
    assert!(!desktop.has_text("Build output"));
    desktop.frame(vec![], |ui| render(ui, &mut workspace, true));
    assert!(desktop.has_text("Build output"));
    desktop.click("Problems", |ui| render(ui, &mut workspace, true));
    assert!(desktop.has_text("Unused symbol"));
    assert!(!desktop.has_text("Invalid type"));
    assert!(desktop.has_text("Editor"));
}
