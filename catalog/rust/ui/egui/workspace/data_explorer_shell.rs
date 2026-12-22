//! Complete filtered, virtualized data explorer shell with inspector drawer.

pub use crate::window_chrome::desktop_viewport;
use crate::{
    action_toolbar::ToolbarAction,
    bulk_action_bar::{BulkActionResponse, bulk_action_bar},
    data_grid_toolbar::{GridToolbarEvent, data_grid_toolbar},
    empty_state::empty_state,
    error_banner::{ErrorBannerEvent, error_banner},
    inspector_panel::inspector_panel,
    loading_skeleton::loading_skeleton_rows,
    status_line::{StatusLine, status_line},
    theme_tokens::UiDensity,
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
};
use eframe::egui::{Frame, Id, Margin, Modal, Panel, Stroke, Ui};

/// Host-owned UI state for [`data_explorer_shell`].
#[derive(Clone, Debug, Default)]
pub struct DataExplorerState {
    /// Active theme.
    pub theme: WorkbenchTheme,
    /// Table density preset.
    pub density: UiDensity,
    /// Live search query text.
    pub query: String,
    /// Whether the right-side detail inspector is open.
    pub inspector_open: bool,
}

/// View state of the explorer's primary table area.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerLoad<'a> {
    /// Initial fetch or rebuild is in progress.
    Loading,
    /// Fetch failed with recoverable banner.
    Error {
        /// Short summary line.
        summary: &'a str,
        /// Optional technical detail.
        detail: Option<&'a str>,
    },
    /// No records match the current search/filter.
    Empty {
        /// Heading text.
        heading: &'a str,
        /// Detail text.
        detail: &'a str,
        /// Optional recovery button label.
        action: Option<&'a str>,
    },
    /// Table slot should be rendered.
    Ready,
}

/// Borrowed frame inputs for [`data_explorer_shell`].
pub struct DataExplorerView<'a> {
    /// Number of active filters displayed in the toolbar badge.
    pub active_filters: usize,
    /// Number of selected rows driving the conditional bulk action bar.
    pub selected_count: usize,
    /// Actions shown inside the bulk bar when `selected_count > 0`.
    pub bulk_actions: &'a [ToolbarAction<'a>],
    /// Optional primary action label in the grid toolbar.
    pub primary_action: Option<&'a str>,
    /// Heading shown in the side inspector panel or modal.
    pub inspector_title: &'a str,
    /// Current loading, error, empty or ready state.
    pub load: ExplorerLoad<'a>,
    /// Bottom status-line labels.
    pub status: StatusLine<'a>,
}

/// Host content slots for [`data_explorer_shell`].
pub struct DataExplorerSlots<T, I> {
    /// Virtualized table slot rendered in `ExplorerLoad::Ready`.
    pub table: T,
    /// Inspector detail slot rendered in the side panel or modal.
    pub inspector: I,
}

/// Events emitted by [`data_explorer_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DataExplorerResponse {
    /// Theme toggle was clicked and already applied.
    pub theme_toggled: bool,
    /// Toolbar event emitted by the compact grid toolbar.
    pub toolbar: Option<GridToolbarEvent>,
    /// Bulk selection action or clear request.
    pub bulk: BulkActionResponse,
    /// Error banner action requested.
    pub error: Option<ErrorBannerEvent>,
    /// Empty-state action button clicked.
    pub empty_action: bool,
}

/// Renders a cohesive data explorer workspace: single-row window chrome (no app
/// name, theme + inspector toggles), non-overlapping wrapping grid toolbar,
/// conditional bulk action bar, loading/error/empty states, table slot,
/// adaptive themed inspector panel/modal (with Escape close) and status line.
pub fn data_explorer_shell(
    ui: &mut Ui,
    id: Id,
    state: &mut DataExplorerState,
    view: &DataExplorerView<'_>,
    slots: DataExplorerSlots<impl FnOnce(&mut Ui), impl FnOnce(&mut Ui)>,
) -> DataExplorerResponse {
    ui.push_id(id, |ui| {
        let style = workbench_style(state.theme);
        ui.set_style(style.clone());
        let palette = WorkbenchPalette::for_theme(state.theme);
        let mut response = DataExplorerResponse::default();
        let wide = ui.available_width() >= 960.0;

        render_chrome(ui, id, state, palette, &mut response);
        Panel::bottom(id.with("status"))
            .exact_size(26.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::new(1.0, palette.border))
                    .inner_margin(Margin::symmetric(12, 3)),
            )
            .show(ui, |ui| status_line(ui, view.status));

        let modal_inspector = render_inspector_panel(
            ui,
            id,
            state,
            wide,
            view.inspector_title,
            palette,
            slots.inspector,
        );
        render_body(ui, id, state, view, palette, slots.table, &mut response);

        if let Some(slot) = modal_inspector {
            let modal = Modal::new(id.with("inspector_modal"))
                .frame(Frame::popup(&style))
                .show(ui.ctx(), |ui| {
                    ui.set_style(style.clone());
                    ui.set_width(ui.ctx().content_rect().width().clamp(180.0, 340.0));
                    inspector_panel(ui, view.inspector_title, slot).close
                });
            if modal.inner || modal.should_close() {
                state.inspector_open = false;
            }
        }

        response
    })
    .inner
}

fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut DataExplorerState,
    palette: WorkbenchPalette,
    response: &mut DataExplorerResponse,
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
                if workbench_icon_button(
                    ui,
                    WorkbenchIcon::Inspector,
                    "Toggle inspector",
                    state.inspector_open,
                )
                .clicked()
                {
                    state.inspector_open = !state.inspector_open;
                }
                let icon = match state.theme {
                    WorkbenchTheme::Dark => WorkbenchIcon::Sun,
                    WorkbenchTheme::Light => WorkbenchIcon::Moon,
                };
                if workbench_icon_button(ui, icon, "Toggle theme", false).clicked() {
                    state.theme = state.theme.toggled();
                    response.theme_toggled = true;
                    ui.ctx().request_repaint();
                }
            });
        });
}

fn render_inspector_panel<I: FnOnce(&mut Ui)>(
    ui: &mut Ui,
    id: Id,
    state: &mut DataExplorerState,
    wide: bool,
    title: &str,
    palette: WorkbenchPalette,
    slot: I,
) -> Option<I> {
    if !state.inspector_open {
        return None;
    }
    if wide {
        let closed = Panel::right(id.with("inspector"))
            .default_size(280.0)
            .size_range(220.0..=380.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::new(1.0, palette.border))
                    .inner_margin(Margin::same(12)),
            )
            .show(ui, |ui| inspector_panel(ui, title, slot).close)
            .inner;
        if closed {
            state.inspector_open = false;
        }
        None
    } else {
        Some(slot)
    }
}

fn render_body(
    ui: &mut Ui,
    id: Id,
    state: &mut DataExplorerState,
    view: &DataExplorerView<'_>,
    palette: WorkbenchPalette,
    table_slot: impl FnOnce(&mut Ui),
    response: &mut DataExplorerResponse,
) {
    Frame::new()
        .fill(palette.canvas)
        .inner_margin(Margin::same(12))
        .show(ui, |ui| {
            ui.take_available_space();
            response.toolbar = data_grid_toolbar(
                ui,
                id.with("grid_toolbar"),
                state.theme,
                &mut state.query,
                view.active_filters,
                &mut state.density,
                view.primary_action,
            );
            ui.add_space(8.0);
            if view.selected_count > 0 {
                response.bulk = bulk_action_bar(ui, view.selected_count, view.bulk_actions);
                ui.add_space(8.0);
            }
            match view.load {
                ExplorerLoad::Loading => loading_skeleton_rows(ui, state.theme, 10, 26.0),
                ExplorerLoad::Error { summary, detail } => {
                    response.error =
                        error_banner(ui, id.with("err"), state.theme, summary, detail, true);
                }
                ExplorerLoad::Empty {
                    heading,
                    detail,
                    action,
                } => {
                    response.empty_action =
                        empty_state(ui, heading, detail, action).is_some_and(|r| r.clicked());
                }
                ExplorerLoad::Ready => table_slot(ui),
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status_line::StatusLevel;
    use eframe::egui::{Context, Event, Key, Modifiers, Pos2, RawInput, Rect, Shape, vec2};

    #[test]
    fn closes_narrow_modal_inspector_on_escape_and_shows_bulk_bar_only_when_selected() {
        let status = StatusLine {
            label: "Ready",
            level: StatusLevel::Healthy,
            context: "2,400 rows",
            metadata: "Compact",
        };
        let ctx = Context::default();
        let mut state = DataExplorerState {
            theme: WorkbenchTheme::Light,
            inspector_open: true,
            ..Default::default()
        };
        let mut step = |width, selected, events| {
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 700.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let _ = data_explorer_shell(
                        ui,
                        Id::unique("exp"),
                        &mut state,
                        &DataExplorerView {
                            active_filters: 1,
                            selected_count: selected,
                            bulk_actions: &[],
                            primary_action: Some("New"),
                            inspector_title: "Details",
                            load: ExplorerLoad::Ready,
                            status,
                        },
                        DataExplorerSlots {
                            table: |ui: &mut Ui| {
                                ui.label("Virtual table");
                            },
                            inspector: |ui: &mut Ui| {
                                ui.label("Row detail");
                            },
                        },
                    );
                },
            );
            out.textures_delta.clear();
            out.shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Text(t) => Some(t.galley.text().to_owned()),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };

        // egui Modal sizes on frame 1 and paints full content on frame 2.
        let _ = step(680.0, 0, vec![]);
        let texts = step(680.0, 0, vec![]);
        assert!(texts.iter().any(|t| t == "Row detail"));
        assert!(!texts.iter().any(|t| t == "Clear selection"));

        let texts_sel = step(
            680.0,
            3,
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        );
        assert!(texts_sel.iter().any(|t| t == "3 selected"));
        assert!(!state.inspector_open);
    }
}
