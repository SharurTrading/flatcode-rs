use std::sync::Arc;

use eframe::egui::{
    self, Align, Button, Color32, FontId, Frame, Grid, Label, Layout, Margin, RichText, ScrollArea,
    Sense, Stroke, TextEdit, TextStyle, Ui, Vec2, Visuals,
};

use crate::{
    actions::{ActionButton, ActionKind, Icon},
    app::{DesktopApp, JobFilter},
    chrome::{self, ACCENT, ACCENT_LIGHT, BACKGROUND, GREEN, INK, LINE, MUTED, RED, SURFACE},
    runner::{JobId, JobState},
    service::{JobSnapshot, Snapshot},
};

const PROGRESS_TRACK: Color32 = Color32::from_rgb(232, 235, 241);
const GREEN_LIGHT: Color32 = Color32::from_rgb(231, 245, 235);
const AMBER: Color32 = Color32::from_rgb(142, 92, 23);
const AMBER_LIGHT: Color32 = Color32::from_rgb(251, 240, 220);
const RED_LIGHT: Color32 = Color32::from_rgb(252, 232, 231);
const GRAY_LIGHT: Color32 = Color32::from_rgb(239, 238, 235);

pub(super) fn configure(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Light);
    ctx.global_style_mut(|style| {
        style.spacing.item_spacing = Vec2::new(10.0, 8.0);
        style.spacing.button_padding = Vec2::new(10.0, 5.0);
        style.spacing.interact_size = Vec2::new(40.0, 30.0);
        style
            .text_styles
            .insert(TextStyle::Body, FontId::proportional(13.0));
        style
            .text_styles
            .insert(TextStyle::Button, FontId::proportional(13.0));
        style
            .text_styles
            .insert(TextStyle::Heading, FontId::proportional(22.0));
        style
            .text_styles
            .insert(TextStyle::Small, FontId::proportional(12.0));
        style
            .text_styles
            .insert(TextStyle::Monospace, FontId::monospace(13.0));
        let mut visuals = Visuals::light();
        visuals.panel_fill = BACKGROUND;
        visuals.window_fill = SURFACE;
        visuals.extreme_bg_color = SURFACE;
        visuals.text_edit_bg_color = Some(SURFACE);
        visuals.override_text_color = Some(INK);
        visuals.weak_text_color = Some(MUTED);
        visuals.selection.bg_fill = ACCENT_LIGHT;
        visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, INK);
        visuals.widgets.inactive.bg_fill = SURFACE;
        visuals.widgets.inactive.weak_bg_fill = SURFACE;
        visuals.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE);
        visuals.widgets.inactive.corner_radius = 6.into();
        visuals.widgets.hovered.bg_fill = ACCENT_LIGHT;
        visuals.widgets.hovered.weak_bg_fill = ACCENT_LIGHT;
        visuals.widgets.hovered.bg_stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.hovered.corner_radius = 6.into();
        visuals.widgets.active.bg_fill = ACCENT_LIGHT;
        visuals.widgets.active.weak_bg_fill = ACCENT_LIGHT;
        visuals.widgets.active.bg_stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.active.corner_radius = 6.into();
        style.visuals = visuals;
    });
}

impl DesktopApp {
    pub(super) fn view(&mut self, ui: &mut Ui, now_ms: u64) {
        ui.painter().rect_filled(ui.max_rect(), 0, BACKGROUND);
        chrome::toolbar(ui, crate::WORKSPACE, "Job workspace", |ui| {
            self.header_actions(ui);
        });

        egui::Panel::bottom("workspace_footer")
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(SURFACE)
                    .inner_margin(Margin::symmetric(18, 6)),
            )
            .show(ui, |ui| self.footer(ui));

        egui::Panel::right("job_inspector")
            .resizable(true)
            .default_size(306.0)
            .size_range(285.0..=380.0)
            .frame(Frame::new().fill(SURFACE).inner_margin(18))
            .show(ui, |ui| {
                ScrollArea::vertical().show(ui, |ui| {
                    self.job_form(ui, now_ms);
                    ui.add_space(18.0);
                    ui.separator();
                    ui.add_space(10.0);
                    self.inspector(ui, now_ms);
                });
            });

        egui::CentralPanel::default()
            .frame(Frame::new().fill(BACKGROUND).inner_margin(22))
            .show(ui, |ui| {
                self.summary(ui);
                ui.add_space(12.0);
                self.queue(ui, now_ms);
            });
    }

    fn header_actions(&mut self, ui: &mut Ui) {
        let (status, foreground) = self.service_status();
        if ui
            .add_enabled(
                self.available(),
                ActionButton::new("Stop service", Icon::Stop, ActionKind::Destructive),
            )
            .clicked()
        {
            self.request_shutdown();
        }
        let (label, icon) = if self.snapshot.paused {
            ("Resume worker", Icon::Play)
        } else {
            ("Pause worker", Icon::Pause)
        };
        if ui
            .add_enabled(
                self.available(),
                ActionButton::new(label, icon, ActionKind::Neutral),
            )
            .clicked()
        {
            self.set_paused(!self.snapshot.paused);
        }
        ui.add_space(4.0);
        chrome::status(ui, status, foreground);
    }

    fn service_status(&self) -> (&'static str, Color32) {
        if self.snapshot.worker_failure.is_some() {
            ("Worker failed", RED)
        } else if self.snapshot.stopped {
            ("Service stopped", MUTED)
        } else if self.shutdown_requested {
            ("Stopping", AMBER)
        } else if self.snapshot.paused {
            ("Worker paused", AMBER)
        } else {
            ("Service ready", GREEN)
        }
    }

    fn footer(&self, ui: &mut Ui) {
        ui.horizontal_centered(|ui| {
            ui.label(caption(format!(
                "Snapshot revision {}",
                self.snapshot.revision
            )));
            ui.separator();
            ui.label(caption(format!(
                "{} cancelled",
                self.snapshot.cancelled_count()
            )));
            ui.separator();
            ui.label(caption(format!(
                "{} awaiting reply",
                self.awaiting_replies()
            )));
            if let Some(failure) = self.snapshot.worker_failure {
                ui.separator();
                ui.label(RichText::new(format!("Worker failure: {failure:?}")).color(RED));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(caption("Local service · One supervised worker"));
            });
        });
    }

    fn summary(&self, ui: &mut Ui) {
        ui.label(RichText::new("Job queue").size(27.0).strong().color(INK));
        ui.label(caption(
            "Schedule work, monitor progress and manage pending jobs.",
        ));
        ui.add_space(8.0);
        let queued = count_state(&self.snapshot, JobState::Queued);
        let running = count_state(&self.snapshot, JobState::Running);
        let pending = count_state(&self.snapshot, JobState::Pending);
        let completed = count_state(&self.snapshot, JobState::Completed);
        ui.columns(4, |columns| {
            for (column, (label, value, detail, color)) in columns.iter_mut().zip([
                ("Pending", pending.to_string(), "Awaiting dispatch", AMBER),
                (
                    "Queued",
                    format!("{queued} / {}", self.capacity),
                    "Queue capacity",
                    ACCENT,
                ),
                ("Running", running.to_string(), "Executing now", ACCENT),
                ("Completed", completed.to_string(), "Successful jobs", GREEN),
            ]) {
                metric(column, label, &value, detail, color);
            }
        });
    }

    fn queue(&mut self, ui: &mut Ui, now_ms: u64) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height(ui.available_height());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Jobs").size(19.0).strong().color(INK));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(caption(format!("{} total", self.snapshot.jobs.len())));
                });
            });

            ui.horizontal_wrapped(|ui| {
                for filter in JobFilter::ALL {
                    let selected = self.filter == filter;
                    if ui
                        .add(Button::selectable(selected, filter.label()))
                        .clicked()
                    {
                        self.filter = filter;
                    }
                }
            });
            ui.separator();
            let snapshot = Arc::clone(&self.snapshot);
            let filter = self.filter;
            let visible_jobs = snapshot
                .jobs
                .iter()
                .filter(|(_, job)| filter.matches(job.state));
            let mut visible_jobs = visible_jobs.peekable();
            if visible_jobs.peek().is_none() {
                ui.vertical_centered(|ui| {
                    ui.add_space((ui.available_height() - 112.0).max(0.0) * 0.5);
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::hover());
                    ui.painter().rect_filled(rect, 10, ACCENT_LIGHT);
                    let icon_rect = egui::Rect::from_center_size(rect.center(), Vec2::splat(25.0));
                    Icon::Queue.paint(ui.painter(), icon_rect, ACCENT);
                    ui.add_space(5.0);
                    ui.label(RichText::new("No jobs to show").size(17.0).strong());
                    ui.label(caption(if self.snapshot.jobs.is_empty() {
                        "Submit a job to start the queue."
                    } else {
                        "Choose another filter to show more jobs."
                    }));
                });
                return;
            }
            let column_width = ui.available_width().mul_add(0.2, -11.2).max(80.0);
            ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    Grid::new("queue_table")
                        .num_columns(5)
                        .min_col_width(column_width)
                        .min_row_height(34.0)
                        .spacing([14.0, 8.0])
                        .with_row_color(|row, _| if row % 2 == 0 { Some(BACKGROUND) } else { None })
                        .show(ui, |ui| {
                            for label in ["JOB ID", "STATUS", "PROGRESS", "SCHEDULE", "ACTION"] {
                                ui.label(caption(label).strong());
                            }
                            ui.end_row();
                            for (&id, job) in visible_jobs {
                                if job_row(ui, id, job, self.selected == Some(id), now_ms) {
                                    self.selected = Some(id);
                                }
                                let action = ui
                                    .push_id(("action", id), |ui| {
                                        row_action(ui, job.state, self.available())
                                    })
                                    .inner;
                                if let Some(action) = action {
                                    match action {
                                        RowAction::Dispatch => self.dispatch(id, now_ms),
                                        RowAction::Cancel => self.cancel(id),
                                    }
                                }
                                ui.end_row();
                            }
                        });
                });
        });
    }

    fn job_form(&mut self, ui: &mut Ui, now_ms: u64) {
        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("New job").size(21.0).strong());
            ui.label(caption("Submit work to the local runner."));
            ui.add_space(8.0);
            ui.label(RichText::new("Job ID").strong());
            ui.add(
                TextEdit::singleline(&mut self.form.id)
                    .id(egui::Id::unique("job-id"))
                    .desired_width(f32::INFINITY),
            );
            ui.label(RichText::new("Schedule delay (ms)").strong());
            ui.add(
                TextEdit::singleline(&mut self.form.delay_ms)
                    .id(egui::Id::unique("schedule-delay"))
                    .desired_width(f32::INFINITY),
            );
            ui.label(caption("Use 0 to dispatch immediately."));
            ui.add_space(6.0);
            if ui
                .add_enabled(
                    self.available(),
                    ActionButton::new("Submit job", Icon::Add, ActionKind::Primary).full_width(),
                )
                .clicked()
            {
                self.submit(now_ms);
            }
            if let Some(notice) = &self.feedback {
                let (foreground, background) = if notice.warning {
                    (AMBER, AMBER_LIGHT)
                } else {
                    (ACCENT, ACCENT_LIGHT)
                };
                Frame::new()
                    .fill(background)
                    .inner_margin(10)
                    .corner_radius(6)
                    .show(ui, |ui| {
                        ui.set_min_width(ui.available_width());
                        ui.label(RichText::new(&notice.message).size(13.0).color(foreground));
                    });
            }
        });
    }

    fn inspector(&mut self, ui: &mut Ui, now_ms: u64) {
        ui.vertical(|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Job details").size(19.0).strong());
            let Some(id) = self.selected else {
                ui.label(caption(
                    "Select a job from the list to view details and available actions.",
                ));
                return;
            };
            let Some(job) = self.snapshot.jobs.get(&id) else {
                ui.label(caption(
                    "Waiting for the acknowledged job to appear in the snapshot.",
                ));
                return;
            };
            ui.label(RichText::new(format!("Job {id}")).size(22.0).strong());
            state_badge(ui, job.state);
            ui.add_space(4.0);
            ui.label(RichText::new(schedule_text(job.scheduled_at, now_ms)).color(MUTED));
            ui.label(caption(format!(
                "Scheduled at {} ms into this session",
                job.scheduled_at
            )));
            ui.horizontal(|ui| {
                ui.label(caption("Progress"));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("{}%", job.progress))
                            .size(13.0)
                            .monospace(),
                    );
                });
            });
            let width = ui.available_width();
            progress_bar(ui, job.progress, width);
            let state = job.state;
            ui.add_space(4.0);
            if state == JobState::Pending
                && ui
                    .add_enabled(
                        self.available(),
                        ActionButton::new("Dispatch pending job", Icon::Play, ActionKind::Neutral)
                            .full_width(),
                    )
                    .clicked()
            {
                self.dispatch(id, now_ms);
            }
            if matches!(state, JobState::Pending | JobState::Queued)
                && ui
                    .add_enabled(
                        self.available(),
                        ActionButton::new("Cancel job", Icon::Cancel, ActionKind::Destructive)
                            .full_width(),
                    )
                    .clicked()
            {
                self.cancel(id);
            }
        });
    }
}

fn card() -> Frame {
    Frame::new()
        .fill(SURFACE)
        .stroke(Stroke::new(1.0, LINE))
        .corner_radius(10)
        .inner_margin(14)
}

fn caption(text: impl Into<String>) -> RichText {
    RichText::new(text).size(12.0).color(MUTED)
}

fn metric(ui: &mut Ui, label: &str, value: &str, detail: &str, color: Color32) {
    card().show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        chrome::status(ui, label, color);
        ui.label(RichText::new(value).size(30.0).strong().color(INK));
        ui.add(Label::new(caption(detail)).truncate());
    });
}

fn count_state(snapshot: &Snapshot, state: JobState) -> usize {
    snapshot
        .jobs
        .values()
        .filter(|job| job.state == state)
        .count()
}

fn badge(ui: &mut Ui, text: &str, foreground: Color32, background: Color32) {
    Frame::new()
        .fill(background)
        .corner_radius(12)
        .inner_margin(Margin::symmetric(9, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(text).size(12.0).strong().color(foreground));
        });
}

fn state_badge(ui: &mut Ui, state: JobState) {
    let (label, foreground, background) = match state {
        JobState::Pending => ("Pending", AMBER, AMBER_LIGHT),
        JobState::Queued => ("Queued", ACCENT, ACCENT_LIGHT),
        JobState::Running => ("Running", ACCENT, ACCENT_LIGHT),
        JobState::Completed => ("Completed", GREEN, GREEN_LIGHT),
        JobState::Cancelled => ("Cancelled", MUTED, GRAY_LIGHT),
        JobState::Failed => ("Failed", RED, RED_LIGHT),
        JobState::Aborted => ("Aborted", RED, RED_LIGHT),
    };
    badge(ui, label, foreground, background);
}

fn progress_bar(ui: &mut Ui, progress: u8, width: f32) {
    ui.scope(|ui| {
        ui.visuals_mut().extreme_bg_color = PROGRESS_TRACK;
        let fill = match progress {
            0 => PROGRESS_TRACK,
            100 => GREEN,
            _ => ACCENT,
        };
        ui.add(
            egui::ProgressBar::new(f32::from(progress) / 100.0)
                .fill(fill)
                .desired_width(width)
                .desired_height(7.0),
        );
    });
}

fn schedule_text(scheduled_at: u64, now_ms: u64) -> String {
    match scheduled_at.checked_sub(now_ms) {
        Some(remaining) if remaining > 0 => format!("In {remaining} ms"),
        Some(_) | None => "Due".into(),
    }
}

fn job_row(ui: &mut Ui, id: JobId, job: &JobSnapshot, selected: bool, now_ms: u64) -> bool {
    let clicked = ui
        .push_id(("job", id), |ui| {
            ui.add(Button::new(RichText::new(format!("#{id}")).monospace()).selected(selected))
                .clicked()
        })
        .inner;
    state_badge(ui, job.state);
    ui.horizontal(|ui| {
        progress_bar(ui, job.progress, 68.0);
        ui.label(caption(format!("{}%", job.progress)).monospace());
    });
    ui.label(caption(schedule_text(job.scheduled_at, now_ms)));
    clicked
}

enum RowAction {
    Dispatch,
    Cancel,
}

fn row_action(ui: &mut Ui, state: JobState, enabled: bool) -> Option<RowAction> {
    match state {
        JobState::Pending => ui
            .add_enabled(
                enabled,
                ActionButton::new("Dispatch", Icon::Play, ActionKind::Neutral),
            )
            .clicked()
            .then_some(RowAction::Dispatch),
        JobState::Queued => ui
            .add_enabled(
                enabled,
                ActionButton::new("Cancel", Icon::Cancel, ActionKind::Destructive),
            )
            .clicked()
            .then_some(RowAction::Cancel),
        JobState::Running
        | JobState::Completed
        | JobState::Cancelled
        | JobState::Failed
        | JobState::Aborted => {
            ui.label(caption("—"));
            None
        }
    }
}
