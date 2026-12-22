//! Complete conflict review and reconciliation workspace shell.

pub use crate::window_chrome::desktop_viewport;
use crate::{
    record_split_view::{RecordPane, record_split_view},
    segmented_control::{SegmentOption, segmented_control},
    status_line::{StatusLine, status_line},
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
};
use eframe::egui::{
    Align, Button, Frame, Id, Layout, Margin, Panel, RichText, ScrollArea, Stroke, Ui, UiBuilder,
};
use std::borrow::Cow;

const BODY_MARGIN: i8 = 12;

/// Host-owned state for [`reconciliation_shell`].
#[derive(Clone, Debug, Default)]
pub struct ReconciliationState {
    /// Active light or dark theme.
    pub theme: WorkbenchTheme,
    /// Filter segment (e.g. All, Conflicts, Changed, Clean).
    pub filter: u64,
    /// Active narrow pane.
    pub narrow_pane: RecordPane,
}

/// Borrowed frame inputs for [`reconciliation_shell`].
pub struct ReconciliationView<'a> {
    /// Status filter segments shown in chrome.
    pub filters: &'a [SegmentOption<'a>],
    /// Unresolved conflict count gating the Apply merge action.
    pub unresolved_conflicts: usize,
    /// Bottom status-line labels.
    pub status: StatusLine<'a>,
}

/// Host content slots for [`reconciliation_shell`].
pub struct ReconciliationSlots<L, D> {
    /// Scrollable record list slot.
    pub list: L,
    /// Scrollable diff review slot.
    pub detail: D,
}

/// Host-handled actions emitted by [`reconciliation_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReconciliationResponse {
    /// Appearance toggle clicked.
    pub theme_toggled: bool,
    /// Segment filter changed.
    pub filter_changed: Option<u64>,
    /// Commit button clicked (enabled only when `unresolved_conflicts == 0`).
    pub commit: bool,
}

/// Renders a conflict-safe reconciliation workspace with single-row chrome,
/// narrow List/Detail switcher, unresolved-conflict counter and commit button
/// gated on zero unresolved conflicts.
pub fn reconciliation_shell(
    ui: &mut Ui,
    id: Id,
    state: &mut ReconciliationState,
    view: &ReconciliationView<'_>,
    slots: ReconciliationSlots<impl FnOnce(&mut Ui), impl FnOnce(&mut Ui)>,
) -> ReconciliationResponse {
    ui.push_id(id, |ui| {
        ui.set_style(workbench_style(state.theme));
        let palette = WorkbenchPalette::for_theme(state.theme);
        let mut response = ReconciliationResponse::default();
        let inner_width = ui.available_width() - f32::from(BODY_MARGIN) * 2.0;
        let narrow = inner_width < 760.0;

        render_chrome(ui, id, state, view, narrow, palette, &mut response);
        Panel::bottom(id.with("status"))
            .exact_size(26.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::new(1.0, palette.border))
                    .inner_margin(Margin::symmetric(12, 3)),
            )
            .show(ui, |ui| status_line(ui, view.status));

        Frame::new()
            .fill(palette.canvas)
            .inner_margin(Margin::same(BODY_MARGIN))
            .show(ui, |ui| {
                ui.take_available_space();
                record_split_view(
                    ui,
                    id.with("split"),
                    state.narrow_pane,
                    |ui| {
                        ScrollArea::vertical()
                            .id_salt(id.with("list"))
                            .auto_shrink([false, false])
                            .show(ui, slots.list);
                    },
                    |ui| {
                        ScrollArea::vertical()
                            .id_salt(id.with("detail"))
                            .auto_shrink([false, false])
                            .show(ui, slots.detail);
                    },
                );
            });

        response
    })
    .inner
}

fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut ReconciliationState,
    view: &ReconciliationView<'_>,
    narrow: bool,
    palette: WorkbenchPalette,
    response: &mut ReconciliationResponse,
) {
    let can_commit = view.unresolved_conflicts == 0;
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
                let commit_label: Cow<'_, str> = if can_commit {
                    Cow::Borrowed("Apply merge")
                } else {
                    Cow::Owned(format!("{} conflict(s) left", view.unresolved_conflicts))
                };
                let commit_btn =
                    Button::new(RichText::new(commit_label.as_ref()).size(12.5).color(
                        if can_commit {
                            palette.text
                        } else {
                            palette.muted
                        },
                    ))
                    .fill(if can_commit {
                        palette.selected
                    } else {
                        palette.surface
                    })
                    .stroke(Stroke::new(
                        1.0,
                        if can_commit {
                            palette.accent.gamma_multiply(0.6)
                        } else {
                            palette.border
                        },
                    ));
                if ui.add_enabled(can_commit, commit_btn).clicked() {
                    response.commit = true;
                }
                let mut left = ui.available_rect_before_wrap();
                left.min.x = left.min.x.max(ui.max_rect().left() + mac_inset);
                if left.width() > 60.0 {
                    ui.scope_builder(
                        UiBuilder::new()
                            .max_rect(left)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| render_chrome_filters(ui, id, state, view, narrow, response),
                    );
                }
            });
        });
}

fn render_chrome_filters(
    ui: &mut Ui,
    id: Id,
    state: &mut ReconciliationState,
    view: &ReconciliationView<'_>,
    narrow: bool,
    response: &mut ReconciliationResponse,
) {
    if !view.filters.is_empty()
        && let Some(next) = segmented_control(
            ui,
            id.with("filters"),
            state.theme,
            view.filters,
            state.filter,
        )
    {
        state.filter = next;
        response.filter_changed = Some(next);
    }
    if narrow {
        let panes = [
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
        let cur = u64::from(state.narrow_pane == RecordPane::Detail);
        if let Some(next) = segmented_control(ui, id.with("narrow_pane"), state.theme, &panes, cur)
        {
            state.narrow_pane = if next == 1 {
                RecordPane::Detail
            } else {
                RecordPane::List
            };
        }
    }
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
    fn gates_commit_on_zero_conflicts_and_shows_narrow_pane_switcher() {
        let status = StatusLine {
            label: "Reviewing",
            level: StatusLevel::Attention,
            context: "Sync",
            metadata: "r12",
        };
        let ctx = Context::default();
        let mut state = ReconciliationState::default();
        let mut step = |width, conflicts, events| {
            let mut resp = ReconciliationResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 620.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    resp = reconciliation_shell(
                        ui,
                        Id::unique("rec"),
                        &mut state,
                        &ReconciliationView {
                            filters: &[],
                            unresolved_conflicts: conflicts,
                            status,
                        },
                        ReconciliationSlots {
                            list: |ui: &mut Ui| {
                                ui.label("List");
                            },
                            detail: |ui: &mut Ui| {
                                ui.label("Diff");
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
            (resp, texts)
        };

        let (blocked, blocked_texts) =
            step(680.0, 2, vec![key_press(Key::Tab), key_press(Key::Enter)]);
        assert!(!blocked.commit);
        assert!(blocked_texts.iter().any(|t| t == "2 conflict(s) left"));
        assert!(blocked_texts.iter().any(|t| t == "Detail"));

        // With 0 conflicts, Tab focuses Apply merge and Enter commits.
        let _ = step(960.0, 0, vec![]);
        let _ = step(960.0, 0, vec![key_press(Key::Tab)]);
        let (committed, _) = step(960.0, 0, vec![key_press(Key::Enter)]);
        assert!(committed.commit);
    }
}
