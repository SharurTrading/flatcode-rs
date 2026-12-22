//! Responsive KPI dashboard shell with single-row chrome and reflowing cards.

pub use crate::window_chrome::desktop_viewport;
use crate::{
    activity_strip::{ActivityItem, activity_strip},
    error_banner::{ErrorBannerEvent, error_banner},
    metric_card::{MetricView, metric_card},
    segmented_control::{SegmentOption, segmented_control},
    status_line::{StatusLine, status_line},
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
};
use eframe::egui::{Align, Frame, Id, Layout, Margin, Panel, ScrollArea, Stroke, Ui, UiBuilder};

/// Host-owned state for [`dashboard_shell`].
#[derive(Clone, Debug, Default)]
pub struct DashboardState {
    /// Active appearance theme.
    pub theme: WorkbenchTheme,
    /// Selected timeframe/segment ID.
    pub timeframe: u64,
}

/// Borrowed frame inputs for [`dashboard_shell`].
pub struct DashboardView<'a> {
    /// Timeframe switcher options.
    pub timeframes: &'a [SegmentOption<'a>],
    /// Summary metric cards laid out in a 4/2/1-column responsive grid.
    pub metrics: &'a [MetricView<'a>],
    /// Optional recoverable error `(summary, detail)`.
    pub error: Option<(&'a str, Option<&'a str>)>,
    /// In-flight background tasks shown in chrome.
    pub tasks: &'a [ActivityItem<'a>],
    /// Bottom status-line labels.
    pub status: StatusLine<'a>,
}

/// Host content slots for [`dashboard_shell`].
pub struct DashboardSlots<A, P, S> {
    /// Supplemental chrome actions.
    pub chrome_actions: A,
    /// Primary chart/visual slot.
    pub primary_visual: P,
    /// Secondary chart/visual slot.
    pub secondary_visual: S,
}

/// Host-handled actions emitted by [`dashboard_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DashboardResponse {
    /// Theme toggle requested and applied to `state.theme`.
    pub theme_toggled: bool,
    /// Timeframe segment changed and applied to `state.timeframe`.
    pub timeframe_changed: Option<u64>,
    /// Recoverable error banner action.
    pub error: Option<ErrorBannerEvent>,
    /// Background task ID whose cancel button was clicked.
    pub cancel_task: Option<u64>,
}

/// Renders a responsive KPI dashboard with single-row timeframe chrome,
/// auto-reflowing metric tiles, dual chart slots, activity strip and error banner.
pub fn dashboard_shell(
    ui: &mut Ui,
    id: Id,
    state: &mut DashboardState,
    view: &DashboardView<'_>,
    slots: DashboardSlots<impl FnOnce(&mut Ui), impl FnOnce(&mut Ui), impl FnOnce(&mut Ui)>,
) -> DashboardResponse {
    ui.push_id(id, |ui| {
        ui.set_style(workbench_style(state.theme));
        let palette = WorkbenchPalette::for_theme(state.theme);
        let mut response = DashboardResponse::default();
        let wide = ui.available_width() >= 760.0;

        render_chrome(
            ui,
            id,
            state,
            view,
            wide,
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
            view,
            palette,
            slots.primary_visual,
            slots.secondary_visual,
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
    state: &mut DashboardState,
    view: &DashboardView<'_>,
    wide: bool,
    palette: WorkbenchPalette,
    chrome_actions: impl FnOnce(&mut Ui),
    response: &mut DashboardResponse,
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
                if wide {
                    chrome_actions(ui);
                    if let Some(task_id) = activity_strip(ui, state.theme, view.tasks) {
                        response.cancel_task = Some(task_id);
                    }
                }
                let mut left = ui.available_rect_before_wrap();
                left.min.x = left.min.x.max(ui.max_rect().left() + mac_inset);
                if left.width() > 60.0 && !view.timeframes.is_empty() {
                    ui.scope_builder(
                        UiBuilder::new()
                            .max_rect(left)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| {
                            if let Some(next) = segmented_control(
                                ui,
                                id.with("timeframes"),
                                state.theme,
                                view.timeframes,
                                state.timeframe,
                            ) {
                                state.timeframe = next;
                                response.timeframe_changed = Some(next);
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
    state: &DashboardState,
    view: &DashboardView<'_>,
    palette: WorkbenchPalette,
    primary_visual: impl FnOnce(&mut Ui),
    secondary_visual: impl FnOnce(&mut Ui),
    response: &mut DashboardResponse,
) {
    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin::same(16))
        .show(ui, |ui| {
            ui.take_available_space();
            ScrollArea::vertical()
                .id_salt(id.with("scroll"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    if let Some((summary, detail)) = view.error {
                        response.error =
                            error_banner(ui, id.with("err"), state.theme, summary, detail, true);
                        ui.add_space(12.0);
                    }
                    if !view.metrics.is_empty() {
                        let avail = ui.available_width();
                        let (cols, cols_f, gaps_f): (usize, f32, f32) = if avail >= 960.0 {
                            (4, 4.0, 3.0)
                        } else if avail >= 560.0 {
                            (2, 2.0, 1.0)
                        } else {
                            (1, 1.0, 0.0)
                        };
                        let gap = 12.0_f32;
                        let card_width = ((avail - gap * gaps_f) / cols_f).max(140.0);
                        for row in view.metrics.chunks(cols) {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = gap;
                                for metric in row {
                                    ui.vertical(|ui| {
                                        ui.set_width(card_width);
                                        metric_card(ui, *metric);
                                    });
                                }
                            });
                            ui.add_space(12.0);
                        }
                    }
                    if ui.available_width() >= 840.0 {
                        let half = ((ui.available_width() - 12.0) * 0.5).max(200.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            ui.vertical(|ui| {
                                ui.set_width(half);
                                primary_visual(ui);
                            });
                            ui.vertical(|ui| {
                                ui.set_width(half);
                                secondary_visual(ui);
                            });
                        });
                    } else {
                        primary_visual(ui);
                        ui.add_space(12.0);
                        secondary_visual(ui);
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{metric_card::MetricTone, status_line::StatusLevel};
    use eframe::egui::{Context, Pos2, RawInput, Rect, vec2};

    #[test]
    fn reflows_four_metrics_and_dual_charts_across_wide_medium_and_narrow_widths() {
        let frames = [
            SegmentOption {
                id: 0,
                label: "7d",
                enabled: true,
            },
            SegmentOption {
                id: 1,
                label: "30d",
                enabled: true,
            },
        ];
        let metric = |label| MetricView {
            label,
            value: "10",
            change: "ok",
            tone: MetricTone::Positive,
            samples: &[Some(1.0), Some(2.0)],
        };
        let metrics = [metric("A"), metric("B"), metric("C"), metric("D")];
        let status = StatusLine {
            label: "Synced",
            level: StatusLevel::Healthy,
            context: "Live",
            metadata: "4",
        };
        for (width, expect_side_by_side) in [(1180.0, true), (700.0, false), (480.0, false)] {
            let ctx = Context::default();
            let mut state = DashboardState::default();
            let mut p_rect = Rect::NOTHING;
            let mut s_rect = Rect::NOTHING;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 720.0))),
                    ..Default::default()
                },
                |ui| {
                    let _ = dashboard_shell(
                        ui,
                        Id::unique("dash"),
                        &mut state,
                        &DashboardView {
                            timeframes: &frames,
                            metrics: &metrics,
                            error: None,
                            tasks: &[],
                            status,
                        },
                        DashboardSlots {
                            chrome_actions: |ui: &mut Ui| {
                                let _ = ui.button("Export");
                            },
                            primary_visual: |ui: &mut Ui| {
                                p_rect = ui.label("Trend").rect;
                            },
                            secondary_visual: |ui: &mut Ui| {
                                s_rect = ui.label("Distribution").rect;
                            },
                        },
                    );
                },
            );
            out.textures_delta.clear();
            if expect_side_by_side {
                assert!((p_rect.top() - s_rect.top()).abs() < 2.0);
                assert!(s_rect.left() > p_rect.right());
            } else {
                assert!(s_rect.top() > p_rect.bottom());
            }
        }
    }
}
