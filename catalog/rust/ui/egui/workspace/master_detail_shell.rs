//! Complete responsive master-detail desktop shell with single-row chrome.

pub use crate::window_chrome::desktop_viewport;
use crate::{
    activity_strip::{ActivityItem, activity_strip},
    empty_state::empty_state,
    error_banner::{ErrorBannerEvent, error_banner},
    loading_skeleton::loading_skeleton_rows,
    record_split_view::{RecordPane, record_split_view},
    segmented_control::{SegmentOption, segmented_control},
    status_line::{StatusLine, status_line},
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
};
use eframe::egui::{Frame, Id, Margin, Panel, ScrollArea, Stroke, Ui};

const BODY_MARGIN: i8 = 12;

/// Persistent UI state owned by the host for [`master_detail_shell`].
#[derive(Clone, Debug, Default)]
pub struct MasterDetailState {
    /// Active light or dark theme.
    pub theme: WorkbenchTheme,
    /// Active pane when inner width is below `record_split_view`'s breakpoint (`760pt`).
    pub narrow_pane: RecordPane,
    /// Active segmented filter ID (caller-defined).
    pub active_filter: u64,
}

/// Content state for the master-detail body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MasterDetailLoad<'a> {
    /// Records are currently loading.
    Loading,
    /// Loading failed with a recoverable message.
    Error {
        /// Short summary shown in the banner.
        summary: &'a str,
        /// Optional technical detail revealed on demand.
        detail: Option<&'a str>,
        /// Whether retrying makes sense.
        can_retry: bool,
    },
    /// No records match the current filter.
    Empty {
        /// Empty-state heading.
        heading: &'a str,
        /// Explanatory detail.
        detail: &'a str,
        /// Optional next-step button label.
        action: Option<&'a str>,
    },
    /// Records are ready to render in the split slots.
    Ready,
}

/// Borrowed frame inputs for [`master_detail_shell`].
pub struct MasterDetailView<'a> {
    /// Top-bar filter segments.
    pub filters: &'a [SegmentOption<'a>],
    /// Current loading, error, empty or ready state.
    pub load: MasterDetailLoad<'a>,
    /// In-flight background tasks shown in the chrome strip.
    pub tasks: &'a [ActivityItem<'a>],
    /// Bottom status-line labels.
    pub status: StatusLine<'a>,
}

/// Host content slots for [`master_detail_shell`].
pub struct MasterDetailSlots<A, L, D> {
    /// Compact primary actions placed inside the chrome bar.
    pub chrome_actions: A,
    /// Scrollable list pane.
    pub list: L,
    /// Scrollable detail pane.
    pub detail: D,
}

/// Host-handled events emitted by [`master_detail_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MasterDetailResponse {
    /// Theme toggle requested and already applied to `state.theme`.
    pub theme_toggled: bool,
    /// New segmented filter selected and already applied to `state.active_filter`.
    pub filter_changed: Option<u64>,
    /// Error banner action requested.
    pub error: Option<ErrorBannerEvent>,
    /// Empty-state recovery button clicked.
    pub empty_action: bool,
    /// Background task ID whose cancel button was clicked.
    pub cancel_task: Option<u64>,
}

/// Renders a restrained master-detail desktop workspace with no app name in
/// chrome, single-row window actions, theme toggle, responsive split view,
/// loading/error/empty states and status line.
pub fn master_detail_shell(
    ui: &mut Ui,
    id: Id,
    state: &mut MasterDetailState,
    view: &MasterDetailView<'_>,
    slots: MasterDetailSlots<impl FnOnce(&mut Ui), impl FnOnce(&mut Ui), impl FnOnce(&mut Ui)>,
) -> MasterDetailResponse {
    ui.push_id(id, |ui| {
        ui.set_style(workbench_style(state.theme));
        let palette = WorkbenchPalette::for_theme(state.theme);
        let mut response = MasterDetailResponse::default();
        let inner_width = ui.available_width() - f32::from(BODY_MARGIN) * 2.0;
        let narrow = inner_width < 760.0;

        render_chrome(
            ui,
            id,
            state,
            view,
            narrow,
            palette,
            slots.chrome_actions,
            &mut response,
        );
        Panel::bottom(id.with("status"))
            .exact_size(26.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::new(1.0, palette.border))
                    .inner_margin(Margin::symmetric(12, 3)),
            )
            .show(ui, |ui| status_line(ui, view.status));

        render_body(
            ui,
            id,
            state,
            view.load,
            palette,
            slots.list,
            slots.detail,
            &mut response,
        );
        response
    })
    .inner
}

#[allow(clippy::too_many_arguments)]
fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut MasterDetailState,
    view: &MasterDetailView<'_>,
    narrow: bool,
    palette: WorkbenchPalette,
    chrome_actions: impl FnOnce(&mut Ui),
    response: &mut MasterDetailResponse,
) {
    Panel::top(id.with("chrome"))
        .exact_size(40.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(Margin::symmetric(10, 4)),
        )
        .show(ui, |ui| {
            let mac_inset = if cfg!(target_os = "macos")
                && !ui.input(|i| i.viewport().fullscreen == Some(true))
            {
                (80.0 - ui.cursor().left()).max(0.0)
            } else {
                0.0
            };
            window_actions(ui, |ui| {
                let icon = match state.theme {
                    WorkbenchTheme::Dark => WorkbenchIcon::Sun,
                    WorkbenchTheme::Light => WorkbenchIcon::Moon,
                };
                if workbench_icon_button(ui, icon, "Toggle theme", false).clicked() {
                    state.theme = state.theme.toggled();
                    response.theme_toggled = true;
                    ui.ctx().request_repaint();
                }
                if !narrow {
                    chrome_actions(ui);
                    if let Some(task_id) = activity_strip(ui, state.theme, view.tasks) {
                        response.cancel_task = Some(task_id);
                    }
                }
                let mut left = ui.available_rect_before_wrap();
                left.min.x = left.min.x.max(ui.max_rect().left() + mac_inset);
                if left.width() > 60.0 {
                    ui.scope_builder(
                        eframe::egui::UiBuilder::new().max_rect(left).layout(
                            eframe::egui::Layout::left_to_right(eframe::egui::Align::Center),
                        ),
                        |ui| {
                            if !view.filters.is_empty()
                                && let Some(next) = segmented_control(
                                    ui,
                                    id.with("filters"),
                                    state.theme,
                                    view.filters,
                                    state.active_filter,
                                )
                            {
                                state.active_filter = next;
                                response.filter_changed = Some(next);
                            }
                            if narrow {
                                let pane_opts = [
                                    SegmentOption {
                                        id: 0,
                                        label: "List",
                                        enabled: true,
                                    },
                                    SegmentOption {
                                        id: 1,
                                        label: "Detail",
                                        enabled: true,
                                    },
                                ];
                                let current = u64::from(state.narrow_pane == RecordPane::Detail);
                                if let Some(next) = segmented_control(
                                    ui,
                                    id.with("narrow_pane"),
                                    state.theme,
                                    &pane_opts,
                                    current,
                                ) {
                                    state.narrow_pane = if next == 1 {
                                        RecordPane::Detail
                                    } else {
                                        RecordPane::List
                                    };
                                }
                            }
                        },
                    );
                }
            });
        });
}

#[allow(clippy::too_many_arguments)]
fn render_body(
    ui: &mut Ui,
    id: Id,
    state: &MasterDetailState,
    load: MasterDetailLoad<'_>,
    palette: WorkbenchPalette,
    list: impl FnOnce(&mut Ui),
    detail: impl FnOnce(&mut Ui),
    response: &mut MasterDetailResponse,
) {
    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin::same(BODY_MARGIN))
        .show(ui, |ui| {
            ui.take_available_space();
            match load {
                MasterDetailLoad::Loading => loading_skeleton_rows(ui, state.theme, 8, 28.0),
                MasterDetailLoad::Error {
                    summary,
                    detail: err_detail,
                    can_retry,
                } => {
                    response.error = error_banner(
                        ui,
                        id.with("error"),
                        state.theme,
                        summary,
                        err_detail,
                        can_retry,
                    );
                }
                MasterDetailLoad::Empty {
                    heading,
                    detail: empty_detail,
                    action,
                } => {
                    response.empty_action =
                        empty_state(ui, heading, empty_detail, action).is_some_and(|r| r.clicked());
                }
                MasterDetailLoad::Ready => {
                    record_split_view(
                        ui,
                        id.with("split"),
                        state.narrow_pane,
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt(id.with("list_scroll"))
                                .auto_shrink([false, false])
                                .show(ui, list);
                        },
                        |ui| {
                            ScrollArea::vertical()
                                .id_salt(id.with("detail_scroll"))
                                .auto_shrink([false, false])
                                .show(ui, detail);
                        },
                    );
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status_line::StatusLevel;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Shape, vec2};

    fn key_press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    #[test]
    fn renders_both_panes_when_wide_and_exposes_switcher_across_narrow_dead_zone() {
        let filters = [
            SegmentOption {
                id: 0,
                label: "List",
                enabled: true,
            },
            SegmentOption {
                id: 1,
                label: "Open",
                enabled: true,
            },
        ];
        let status = StatusLine {
            label: "Ready",
            level: StatusLevel::Healthy,
            context: "12 items",
            metadata: "UTF-8",
        };
        for (width, expect_list, expect_detail, expect_switcher) in [
            (1080.0, true, true, false),
            // Width 770 sits inside [760, 784) where inner width is 746 (< 760).
            (770.0, true, false, true),
        ] {
            let ctx = Context::default();
            let mut state = MasterDetailState::default();
            let mut saw_list = false;
            let mut saw_detail = false;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 640.0))),
                    ..Default::default()
                },
                |ui| {
                    let _ = master_detail_shell(
                        ui,
                        Id::unique("md"),
                        &mut state,
                        &MasterDetailView {
                            filters: &filters,
                            load: MasterDetailLoad::Ready,
                            tasks: &[],
                            status,
                        },
                        MasterDetailSlots {
                            chrome_actions: |ui: &mut Ui| {
                                let _ = ui.button("Add");
                            },
                            list: |ui: &mut Ui| {
                                saw_list = true;
                                ui.label("List item");
                            },
                            detail: |ui: &mut Ui| {
                                saw_detail = true;
                                ui.label("Detail body");
                            },
                        },
                    );
                },
            );
            out.textures_delta.clear();
            let texts: Vec<String> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect();
            assert_eq!(saw_list, expect_list);
            assert_eq!(saw_detail, expect_detail);
            assert_eq!(texts.iter().any(|t| t == "Detail"), expect_switcher);
        }
    }

    #[test]
    fn toggles_theme_and_emits_empty_recovery_action() {
        let status = StatusLine {
            label: "Empty",
            level: StatusLevel::Neutral,
            context: "0 items",
            metadata: "",
        };
        let ctx = Context::default();
        let mut state = MasterDetailState::default();
        let step = |state: &mut MasterDetailState, events, load| {
            let mut resp = MasterDetailResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 500.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    resp = master_detail_shell(
                        ui,
                        Id::unique("md_act"),
                        state,
                        &MasterDetailView {
                            filters: &[],
                            load,
                            tasks: &[],
                            status,
                        },
                        MasterDetailSlots {
                            chrome_actions: |_: &mut Ui| {},
                            list: |_: &mut Ui| {},
                            detail: |_: &mut Ui| {},
                        },
                    );
                },
            );
            out.textures_delta.clear();
            resp
        };
        let empty = MasterDetailLoad::Empty {
            heading: "No items",
            detail: "Add one.",
            action: Some("New"),
        };
        let _ = step(&mut state, vec![], empty);
        let _ = step(&mut state, vec![key_press(Key::Tab)], empty);
        let toggled = step(&mut state, vec![key_press(Key::Enter)], empty);
        assert!(toggled.theme_toggled);
        assert_eq!(state.theme, WorkbenchTheme::Light);

        // Next Tab moves from theme icon to the empty-state recovery button.
        let mut recovered = MasterDetailResponse::default();
        for _ in 0..3 {
            let _ = step(&mut state, vec![key_press(Key::Tab)], empty);
            recovered = step(&mut state, vec![key_press(Key::Enter)], empty);
            if recovered.empty_action {
                break;
            }
        }
        assert!(recovered.empty_action);
    }
}
