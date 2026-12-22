//! Staged import review workspace shell with validation gate and commit controls.

pub use crate::window_chrome::desktop_viewport;
use crate::{
    error_banner::{ErrorBannerEvent, error_banner},
    status_line::{StatusLine, status_line},
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
    workflow_steps::{WorkflowStep, workflow_steps},
};
use eframe::egui::{Button, Frame, Id, Margin, Panel, RichText, ScrollArea, Stroke, Ui};

/// Host-owned UI state for [`import_review_shell`].
#[derive(Clone, Debug, Default)]
pub struct ImportReviewState {
    /// Active light or dark theme.
    pub theme: WorkbenchTheme,
}

/// Borrowed frame inputs for [`import_review_shell`].
pub struct ImportReviewView<'a> {
    /// Ordered workflow steps displayed above the preview.
    pub steps: &'a [WorkflowStep<'a>],
    /// Whether the commit button is enabled.
    pub can_commit: bool,
    /// Label for the primary commit button.
    pub commit_label: &'a str,
    /// Optional recoverable error `(summary, detail)`.
    pub error: Option<(&'a str, Option<&'a str>)>,
    /// Bottom status-line labels.
    pub status: StatusLine<'a>,
}

/// Host-handled actions emitted by [`import_review_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ImportReviewResponse {
    /// Appearance toggle clicked.
    pub theme_toggled: bool,
    /// Import commit clicked (enabled only when `can_commit` is true).
    pub commit: bool,
    /// Cancel/back clicked.
    pub cancel: bool,
    /// Error banner action requested.
    pub error: Option<ErrorBannerEvent>,
}

/// Renders a clean import workflow workspace combining ordered step progress,
/// optional error banner, scrollable preview/quarantine body and gated commit chrome.
pub fn import_review_shell(
    ui: &mut Ui,
    id: Id,
    state: &mut ImportReviewState,
    view: &ImportReviewView<'_>,
    preview_slot: impl FnOnce(&mut Ui),
) -> ImportReviewResponse {
    ui.push_id(id, |ui| {
        ui.set_style(workbench_style(state.theme));
        let palette = WorkbenchPalette::for_theme(state.theme);
        let mut response = ImportReviewResponse::default();

        render_chrome(ui, id, state, view, palette, &mut response);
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
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ui.take_available_space();
                ScrollArea::vertical()
                    .id_salt(id.with("preview"))
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        if !view.steps.is_empty() {
                            workflow_steps(ui, view.steps);
                            ui.add_space(12.0);
                        }
                        if let Some((summary, detail)) = view.error {
                            response.error = error_banner(
                                ui,
                                id.with("err"),
                                state.theme,
                                summary,
                                detail,
                                true,
                            );
                            ui.add_space(12.0);
                        }
                        preview_slot(ui);
                    });
            });

        response
    })
    .inner
}

fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut ImportReviewState,
    view: &ImportReviewView<'_>,
    palette: WorkbenchPalette,
    response: &mut ImportReviewResponse,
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
                let commit_btn = Button::new(RichText::new(view.commit_label).size(12.5).color(
                    if view.can_commit {
                        palette.text
                    } else {
                        palette.muted
                    },
                ))
                .fill(if view.can_commit {
                    palette.selected
                } else {
                    palette.surface
                })
                .stroke(Stroke::new(
                    1.0,
                    if view.can_commit {
                        palette.accent.gamma_multiply(0.6)
                    } else {
                        palette.border
                    },
                ))
                .truncate();
                if ui.add_enabled(view.can_commit, commit_btn).clicked() {
                    response.commit = true;
                }
                if ui
                    .add(
                        Button::new(RichText::new("Cancel").size(12.5).color(palette.muted))
                            .frame(false),
                    )
                    .clicked()
                {
                    response.cancel = true;
                }
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{status_line::StatusLevel, workflow_steps::StepState};
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, vec2};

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
    fn gates_commit_button_and_emits_cancel_and_commit_events() {
        let steps = [
            WorkflowStep {
                label: "Map columns",
                detail: "Matched 6 of 6",
                state: StepState::Complete,
            },
            WorkflowStep {
                label: "Validate rows",
                detail: "2 rows quarantined",
                state: StepState::Failed,
            },
        ];
        let status = StatusLine {
            label: "Blocked",
            level: StatusLevel::Attention,
            context: "2 issues",
            metadata: "CSV",
        };
        let ctx = Context::default();
        let mut state = ImportReviewState::default();
        let mut step = |can_commit, events| {
            let mut resp = ImportReviewResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(840.0, 620.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    resp = import_review_shell(
                        ui,
                        Id::unique("imp"),
                        &mut state,
                        &ImportReviewView {
                            steps: &steps,
                            can_commit,
                            commit_label: "Import 98 rows",
                            error: Some(("Two rows failed validation", Some("row 4: bad decimal"))),
                            status,
                        },
                        |ui| {
                            ui.label("Preview grid");
                        },
                    );
                },
            );
            out.textures_delta.clear();
            resp
        };

        assert!(!step(false, vec![key_press(Key::Tab), key_press(Key::Enter)]).commit);
        let _ = step(true, vec![]);
        let _ = step(true, vec![key_press(Key::Tab)]);
        let committed = step(true, vec![key_press(Key::Enter)]);
        assert!(committed.commit);
        let _ = step(true, vec![key_press(Key::Tab)]);
        let cancelled = step(true, vec![key_press(Key::Enter)]);
        assert!(cancelled.cancel);
    }
}
