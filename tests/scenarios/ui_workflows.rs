use crate::{
    collection_editor::{CollectionEditor, EditableRecord},
    command_palette::WorkbenchCommand,
    destination_switcher::Destination,
    diagnostic_browser::{Diagnostic, DiagnosticSeverity},
    diagnostics_workspace::DiagnosticsWorkspace,
    document_tabs::{DocumentTab, TabEvent},
    filtered_console::FilteredConsole,
    job_monitor::{JobBoard, WorkStatus, job_monitor},
    location_history::LocationHistory,
    navigation_list::{NavGroup, NavItem},
    record_browser::{RecordBrowser, RecordIndex},
    save_workspace::{LocalStore, Mutation, SaveSession, SaveStatus, SaveWorkspace},
    searchable_destinations::SearchableDestinations,
    status_line::{StatusLevel, StatusLine},
    tool_console::{ConsoleLine, ConsoleTone},
    workbench::{WorkbenchResponse, WorkbenchSlots, WorkbenchState, WorkbenchView, workbench},
    workbench_icon::WorkbenchIcon,
    workspace_history_bar::workspace_history_bar,
};
use eframe::egui::{
    Context, Event, Id, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Shape, TextEdit, Ui,
    vec2,
};
use std::{
    num::{NonZeroU32, NonZeroUsize},
    sync::mpsc,
    time::Duration,
};

struct Rendered<T> {
    result: T,
    labels: Vec<(String, Pos2)>,
}

impl<T> Rendered<T> {
    fn has(&self, label: &str) -> bool {
        self.labels.iter().any(|(text, _)| text == label)
    }

    fn position(&self, label: &str) -> Pos2 {
        self.labels
            .iter()
            .find(|(text, _)| text == label)
            .unwrap_or_else(|| panic!("Missing {label} in {:?}", self.labels))
            .1
    }
}

struct Headless {
    context: Context,
    width: f32,
}

impl Headless {
    fn new(width: f32) -> Self {
        Self {
            context: Context::default(),
            width,
        }
    }

    fn draw<T>(&self, events: Vec<Event>, mut show: impl FnMut(&mut Ui) -> T) -> Rendered<T> {
        let mut result = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(self.width, 720.0))),
                events,
                ..Default::default()
            },
            |ui| result = Some(show(ui)),
        );
        output.textures_delta.clear();
        let labels = output
            .shapes
            .iter()
            .filter_map(|shape| {
                let Shape::Text(text) = &shape.shape else {
                    return None;
                };
                let center = Rect::from_min_size(text.pos, text.galley.size()).center();
                shape
                    .clip_rect
                    .contains(center)
                    .then(|| (text.galley.text().to_owned(), center))
            })
            .collect();
        Rendered {
            result: result.expect("UI frame rendered"),
            labels,
        }
    }

    fn click<T>(&self, label: &str, mut show: impl FnMut(&mut Ui) -> T) -> Rendered<T> {
        self.draw(vec![], &mut show);
        let position = self.draw(vec![], &mut show).position(label);
        self.draw(pointer(position, true), &mut show);
        self.draw(pointer(position, false), show)
    }
}

fn pointer(pos: Pos2, pressed: bool) -> Vec<Event> {
    vec![
        Event::PointerMoved(pos),
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        },
    ]
}

fn key(key: Key, modifiers: Modifiers) -> Vec<Event> {
    [true, false]
        .into_iter()
        .map(|pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        })
        .collect()
}

#[test]
fn workbench_routes_navigation_document_and_filtered_commands_to_the_host() {
    let items = [NavItem {
        id: 12,
        label: "Shipments",
        detail: "Pending shipments",
        icon: WorkbenchIcon::Dashboard,
    }];
    let groups = [NavGroup {
        heading: "Warehouse",
        items: &items,
    }];
    let tabs = [DocumentTab {
        id: 24,
        label: "Manifest",
        closable: true,
        dirty: false,
    }];
    let commands = [
        WorkbenchCommand {
            id: 36,
            label: "Export",
            detail: "CSV manifest",
            shortcut: "",
        },
        WorkbenchCommand {
            id: 48,
            label: "Export",
            detail: "PDF manifest",
            shortcut: "",
        },
    ];
    let view = WorkbenchView {
        workspace: "Warehouse",
        navigation: &groups,
        selected_navigation: None,
        tabs: &tabs,
        active_tab: None,
        commands: &commands,
        inspector_title: "Details",
        status: StatusLine {
            label: "Ready",
            level: StatusLevel::Healthy,
            context: "Shipping",
            metadata: "",
        },
        accept_shortcut: true,
    };
    let gui = Headless::new(1280.0);
    let mut state = WorkbenchState::default();
    let mut show = |ui: &mut Ui| {
        workbench(
            ui,
            Id::unique("warehouse"),
            &mut state,
            &view,
            WorkbenchSlots {
                main: |ui: &mut Ui| {
                    ui.label("Packing station");
                },
                sidebar: |ui: &mut Ui| {
                    ui.label("Warehouse controls");
                },
                inspector: |_: &mut Ui| {},
                toolbar: |_: &mut Ui| {},
            },
        )
    };

    assert_eq!(
        gui.click("Shipments", &mut show).result,
        WorkbenchResponse {
            navigate: Some(12),
            ..Default::default()
        }
    );
    assert_eq!(
        gui.click("Manifest", &mut show).result,
        WorkbenchResponse {
            tab: Some(TabEvent::Activate(24)),
            ..Default::default()
        }
    );
    gui.draw(key(Key::K, Modifiers::COMMAND), &mut show);
    gui.draw(vec![], &mut show);
    let filtered = gui.draw(vec![Event::Text("pdf".into())], &mut show);
    assert!(filtered.has("Export"));
    assert_eq!(filtered.result, WorkbenchResponse::default());
    let chosen = gui.draw(key(Key::Enter, Modifiers::NONE), &mut show);
    assert_eq!(
        chosen.result,
        WorkbenchResponse {
            command: Some(48),
            ..Default::default()
        }
    );
    let idle = gui.draw(vec![], show);
    assert!(idle.has("Packing station"));
    assert!(!idle.has("Command palette"));
    assert_eq!(idle.result, WorkbenchResponse::default());
    assert!(!state.palette.is_open());
}

#[test]
fn save_workspace_commits_only_after_draft_edit_and_explicit_save() {
    let directory = tempfile::tempdir().expect("temporary journal directory");
    let journal = directory.path().join("notes.journal");
    std::fs::File::create_new(&journal).expect("new journal");
    let open = || LocalStore::open(&journal, NonZeroU32::new(256).unwrap()).unwrap();
    let mut session = SaveSession::start(open()).unwrap();
    let mut workspace = SaveWorkspace::default();
    let mut draft = String::from("Initial");
    let gui = Headless::new(960.0);
    let mut encoded = 0;
    let mut show = |ui: &mut Ui| {
        workspace.show(
            ui,
            &mut session,
            &mut draft,
            |ui, text| {
                if ui.button("Revise title").clicked() {
                    *text = "Edited title".into();
                    true
                } else {
                    false
                }
            },
            |ui, text| ui.text_edit_singleline(text).changed(),
            |text| {
                encoded += 1;
                vec![Mutation::Put {
                    key: b"title".to_vec(),
                    value: text.as_bytes().to_vec(),
                }]
            },
        );
        session.status()
    };
    assert!(matches!(
        gui.click("Save", &mut show).result,
        SaveStatus::Clean(0)
    ));
    assert!(matches!(
        gui.click("Revise title", &mut show).result,
        SaveStatus::Modified
    ));
    assert!(gui.draw(vec![], &mut show).has("Unsaved changes"));
    gui.click("Save", show);
    assert_eq!(encoded, 1);
    assert!(matches!(session.finish(), SaveStatus::Clean(1)));
    assert_eq!(open().get(b"title"), Some(b"Edited title".as_slice()));
}

#[test]
fn diagnostics_workspace_tab_round_trip_preserves_filter_and_editor_result() {
    let diagnostics = [
        Diagnostic {
            id: 11,
            severity: DiagnosticSeverity::Error,
            location: "manifest.rs",
            message: "Invalid parcel",
        },
        Diagnostic {
            id: 12,
            severity: DiagnosticSeverity::Warning,
            location: "routing.rs",
            message: "Unknown destination",
        },
    ];
    let log = [ConsoleLine {
        source: "Build",
        message: "Build complete",
        tone: ConsoleTone::Output,
    }];
    let gui = Headless::new(960.0);
    let mut workspace = DiagnosticsWorkspace::default();
    let mut show = |ui: &mut Ui| {
        let response = workspace.show(ui, Id::unique("cargo"), &diagnostics, &log, true, |ui| {
            ui.label("Manifest editor");
            "editor result"
        });
        assert_eq!(response.main, "editor result");
        response.diagnostic
    };
    let warnings = gui.click("Warning", &mut show);
    assert!(warnings.has("Unknown destination"));
    assert!(!warnings.has("Invalid parcel"));
    let output = gui.click("Output", &mut show);
    assert!(output.has("Build complete"));
    assert!(!output.has("Unknown destination"));
    assert!(output.has("Manifest editor"));
    let problems = gui.click("Problems", &mut show);
    assert!(problems.has("Unknown destination"));
    assert!(!problems.has("Invalid parcel"));
    assert_eq!(gui.click("Unknown destination", &mut show).result, Some(12));
    assert_eq!(gui.draw(vec![], show).result, None);
}

#[test]
fn filtered_console_checkbox_changes_filter_without_reordering_or_mutating_log() {
    let gui = Headless::new(880.0);
    let log = [
        ConsoleLine {
            source: "Build",
            message: "Started",
            tone: ConsoleTone::Output,
        },
        ConsoleLine {
            source: "Build",
            message: "Retrying",
            tone: ConsoleTone::Warning,
        },
        ConsoleLine {
            source: "Build",
            message: "Missing package",
            tone: ConsoleTone::Error,
        },
        ConsoleLine {
            source: "Tests",
            message: "Failed",
            tone: ConsoleTone::Error,
        },
    ];
    let mut console = FilteredConsole {
        query: "build".into(),
        ..Default::default()
    };
    let mut show = |ui: &mut Ui| {
        console.show(ui, Id::unique("output"), &log);
        (console.attention_only, console.follow_tail)
    };
    let warnings = gui.click("Warnings and errors", &mut show);
    assert_eq!(warnings.result, (true, true));
    assert!(!warnings.has("Started"));
    assert!(!warnings.has("Error: Failed"));
    assert!(
        warnings.position("Warning: Retrying").y < warnings.position("Error: Missing package").y
    );
    let paused = gui.click("Follow output", &mut show);
    assert_eq!(paused.result, (true, false));
    assert!(paused.has("Warning: Retrying"));
    let all = gui.click("Warnings and errors", show);
    assert_eq!(all.result, (false, false));
    assert!(all.position("Started").y < all.position("Warning: Retrying").y);
    assert!(!all.has("Error: Failed"));
}

#[test]
fn workspace_history_bar_reports_navigation_and_drops_forward_branch_after_new_visit() {
    let gui = Headless::new(640.0);
    let mut history = LocationHistory::new("Manifest", NonZeroUsize::new(3).unwrap());
    history.visit("Parcel");
    history.visit("Depot");
    let mut show = |ui: &mut Ui| workspace_history_bar(ui, &mut history, |name| name).copied();
    assert_eq!(gui.click("←", &mut show).result, Some("Parcel"));
    assert_eq!(gui.click("←", &mut show).result, Some("Manifest"));
    assert_eq!(gui.click("←", &mut show).result, None);
    assert_eq!(gui.click("→", show).result, Some("Parcel"));
    history.visit("Driver");
    let mut show = |ui: &mut Ui| workspace_history_bar(ui, &mut history, |name| name).copied();
    let forward = gui.click("→", &mut show);
    assert_eq!(forward.result, None);
    assert!(forward.has("Driver"));
    assert_eq!(gui.click("←", show).result, Some("Parcel"));
}

#[test]
fn job_monitor_preserves_input_when_cancel_wins_and_capacity_can_be_reused() {
    let (started, running) = mpsc::channel();
    let (release, blocked) = mpsc::channel();
    let wait = Duration::from_secs(5);
    let mut board = JobBoard::start(NonZeroUsize::MIN, move |input, report| {
        started.send(input).unwrap();
        if input == "initial" {
            report(42_u8);
            blocked.recv_timeout(wait).unwrap();
        }
        Ok::<_, &'static str>(input)
    })
    .unwrap();
    board.submit(1, "initial").unwrap();
    assert_eq!(running.recv_timeout(wait).unwrap(), "initial");
    board.submit(2, "second").unwrap();
    let gui = Headless::new(760.0);
    let withdrawn = gui.click("Cancel", |ui| {
        job_monitor(ui, &board, |id| format!("Upload {id}"), |value| *value)
    });
    assert_eq!(withdrawn.result, Some("second"));
    assert!(matches!(
        board.status(&2).unwrap().as_ref(),
        WorkStatus::Cancelled
    ));
    assert_eq!(
        board.submit(2, "second").unwrap_err().into_parts(),
        (2, "second")
    );
    assert!(board.forget(&2));
    board.submit(2, withdrawn.result.unwrap()).unwrap();
    release.send(()).unwrap();
    assert_eq!(running.recv_timeout(wait).unwrap(), "second");
    board.shutdown().unwrap();
}

#[derive(Clone, Debug, PartialEq)]
struct Parcel {
    id: u64,
    label: String,
}

impl EditableRecord for Parcel {
    fn id(&self) -> u64 {
        self.id
    }
}

#[test]
fn collection_editor_discard_reloads_external_changes_before_reapplying() {
    let gui = Headless::new(1100.0);
    let mut editor = CollectionEditor::default();
    let mut records = vec![
        Parcel {
            id: 7,
            label: "Parcel seven".into(),
        },
        Parcel {
            id: 8,
            label: "Parcel eight".into(),
        },
    ];
    let render = |ui: &mut Ui, editor: &mut CollectionEditor<Parcel>, records: &mut Vec<Parcel>| {
        editor.show(
            ui,
            records,
            |parcel| &parcel.label,
            |ui, parcel| {
                ui.text_edit_singleline(&mut parcel.label);
            },
            |parcel| {
                if parcel.label.trim().is_empty() {
                    Err("Label required".into())
                } else {
                    Ok(())
                }
            },
        )
    };
    let mut show = |ui: &mut Ui| render(ui, &mut editor, &mut records);
    gui.draw(vec![], &mut show);
    // The active row's name appears in both the list and inspector, so choose another row.
    assert!(!gui.click("Parcel eight", show).result);
    assert_eq!(editor.session.selected(), Some(8));

    editor.session.draft_mut().unwrap().label = "Local revision".into();
    records[1].label = "External revision".into();
    let mut show = |ui: &mut Ui| render(ui, &mut editor, &mut records);
    let blocked = gui.click("Apply", &mut show);
    assert!(!blocked.result);
    assert!(blocked.has("Record changed elsewhere. Discard to reload."));
    assert!(!gui.click("Discard", show).result);
    assert_eq!(records[1].label, "External revision");
    assert_eq!(editor.session.draft(), Some(&records[1]));
    editor.session.draft_mut().unwrap().label = "Merged parcel".into();
    assert!(
        gui.click("Apply", |ui| render(ui, &mut editor, &mut records))
            .result
    );
    assert_eq!(records[1].id, 8);
    assert_eq!(records[1].label, "Merged parcel");
    assert_eq!(records[0].label, "Parcel seven");
}

#[test]
fn record_browser_next_page_replaces_inspector_selection_and_removal_clamps_page() {
    let gui = Headless::new(1120.0);
    let mut index = RecordIndex::default();
    index.replace(10, "Red parcel", "red parcel");
    index.replace(20, "Blue parcel", "blue parcel");
    index.replace(30, "Green parcel", "green parcel");
    let mut browser = RecordBrowser::new(NonZeroUsize::MIN);
    let render = |ui: &mut Ui, browser: &mut RecordBrowser, index: &RecordIndex<&str>| {
        browser.show(
            ui,
            Id::unique("parcel records"),
            index,
            "Search parcels",
            |name| name,
            |ui, id, name| {
                ui.label(format!("Details for {name}"));
                id
            },
        )
    };
    let mut show = |ui: &mut Ui| render(ui, &mut browser, &index);
    let first = gui.click("Red parcel", &mut show);
    assert_eq!(first.result, Some(10));
    assert!(first.has("Details for Red parcel"));
    let next = gui.click("Next", &mut show);
    assert_eq!(next.result, None);
    assert!(!next.has("Details for Red parcel"));
    assert!(next.has("Blue parcel"));
    assert_eq!(gui.click("Blue parcel", &mut show).result, Some(20));
    assert_eq!(gui.click("Next", &mut show).result, None);
    assert_eq!(gui.click("Green parcel", show).result, Some(30));
    assert_eq!(browser.selected(), Some(30));
    assert_eq!(index.remove(30), Some("Green parcel"));
    let remaining = gui.draw(vec![], |ui| render(ui, &mut browser, &index));
    assert_eq!(remaining.result, None);
    assert_eq!(browser.selected(), None);
    assert!(remaining.has("2–2 of 2"));
    assert!(remaining.has("Blue parcel"));
}

#[test]
fn searchable_destinations_keeps_identity_across_reorder_and_respects_focus() {
    let gui = Headless::new(760.0);
    let id = Id::unique("destination search");
    let destinations = [
        Destination {
            id: 1,
            label: "main.rs",
            location: "client/src",
        },
        Destination {
            id: 2,
            label: "main.rs",
            location: "server/src",
        },
        Destination {
            id: 3,
            label: "config.rs",
            location: "server/src",
        },
    ];
    let mut search = SearchableDestinations::default();
    let outside = id.with("outside");
    let mut outside_text = String::new();
    let mut render =
        |ui: &mut Ui, search: &mut SearchableDestinations, rows: &[Destination<'_>]| {
            ui.add(TextEdit::singleline(&mut outside_text).id(outside));
            search.show(ui, id, rows)
        };
    gui.draw(vec![], |ui| render(ui, &mut search, &destinations));
    gui.context.memory_mut(|memory| memory.request_focus(id));
    gui.draw(vec![], |ui| render(ui, &mut search, &destinations));
    gui.draw(key(Key::ArrowDown, Modifiers::NONE), |ui| {
        render(ui, &mut search, &destinations)
    });
    let reordered = [destinations[2], destinations[0], destinations[1]];
    assert_eq!(
        gui.draw(key(Key::Enter, Modifiers::NONE), |ui| render(
            ui,
            &mut search,
            &reordered
        ))
        .result,
        Some(2)
    );
    gui.context
        .memory_mut(|memory| memory.request_focus(outside));
    assert_eq!(
        gui.draw(key(Key::Enter, Modifiers::NONE), |ui| render(
            ui,
            &mut search,
            &reordered
        ))
        .result,
        None
    );
    gui.context.memory_mut(|memory| memory.request_focus(id));
    gui.draw(vec![Event::Text("config".into())], |ui| {
        render(ui, &mut search, &reordered)
    });
    assert_eq!(
        gui.draw(key(Key::Enter, Modifiers::NONE), |ui| render(
            ui,
            &mut search,
            &reordered
        ))
        .result,
        Some(3)
    );
}
