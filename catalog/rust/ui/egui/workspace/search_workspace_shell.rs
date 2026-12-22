//! Search workspace shell with unified query chrome, facet sidebar and result states.

pub use crate::error_banner::ErrorBannerEvent;
pub use crate::window_chrome::desktop_viewport;
use crate::{
    empty_state::empty_state,
    error_banner::error_banner,
    loading_skeleton::loading_skeleton_rows,
    status_line::{StatusLine, status_line},
    theme_tokens::{ThemeTokens, UiDensity},
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
};
use eframe::egui::{
    CornerRadius, Frame, Id, Key, Margin, Modal, Panel, RichText, Role, ScrollArea, Stroke,
    TextEdit, Ui, WidgetInfo,
};

const WIDE_BREAKPOINT: f32 = 900.0;
const MEDIUM_BREAKPOINT: f32 = 680.0;

/// Host-owned UI state for [`search_workspace_shell`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchWorkspaceState {
    /// Active light or dark theme.
    pub theme: WorkbenchTheme,
    /// Visual density controlling chrome, spacing and status bar metrics.
    pub density: UiDensity,
    /// Whether the left facet sidebar (or narrow modal drawer) is visible.
    pub facets_open: bool,
    /// Whether the optional right preview pane is visible on wide viewports.
    pub preview_open: bool,
}

impl Default for SearchWorkspaceState {
    fn default() -> Self {
        Self {
            theme: WorkbenchTheme::Dark,
            density: UiDensity::Comfortable,
            facets_open: true,
            preview_open: true,
        }
    }
}

/// Visual state rendered inside the main results pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchResultsState<'a> {
    /// Shows placeholder skeleton rows during active search.
    Loading {
        /// Number of skeleton rows to paint.
        rows: usize,
    },
    /// Shows a recoverable error banner with optional collapsed detail.
    Error {
        /// Short human-readable failure summary.
        summary: &'a str,
        /// Optional technical detail revealed on demand.
        detail: Option<&'a str>,
        /// Whether the caller supports retrying the search.
        can_retry: bool,
    },
    /// Shows a restrained empty state with optional recovery button.
    Empty {
        /// Heading explaining the empty condition.
        heading: &'a str,
        /// Supporting guidance text.
        detail: &'a str,
        /// Optional button label such as `"Reset filters"`.
        action_label: Option<&'a str>,
    },
    /// Renders caller-supplied ranked results inside the scrollable pane.
    Ready,
}

/// Borrowed inputs rendered by [`search_workspace_shell`].
pub struct SearchWorkspaceView<'a> {
    /// Placeholder text displayed when the search input is empty.
    pub placeholder: &'a str,
    /// Heading shown above the facet sidebar.
    pub facets_title: &'a str,
    /// Whether the host exposes an optional right preview pane.
    pub preview_enabled: bool,
    /// Active results state controlling skeletons, errors, empty view or ready slot.
    pub results_state: SearchResultsState<'a>,
    /// Footer status-line content.
    pub status: StatusLine<'a>,
}

/// Content slots supplied to [`search_workspace_shell`].
pub struct SearchWorkspaceSlots<F, R, P> {
    /// Left facet/filter sidebar content.
    pub facets: F,
    /// Main ranked results content (rendered only when [`SearchResultsState::Ready`]).
    pub results: R,
    /// Optional right preview/detail content.
    pub preview: P,
}

/// Query input event emitted by [`search_workspace_shell`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchQueryEvent {
    /// Query text changed via typing.
    Changed,
    /// User pressed Enter inside the search box.
    Submitted,
    /// User clicked the clear icon button (query string is now empty).
    Cleared,
}

/// Chrome control toggled during the current frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchChromeToggle {
    /// User toggled the light/dark theme button.
    Theme,
    /// User toggled the facet sidebar button.
    Facets,
    /// User toggled the preview pane button.
    Preview,
}

/// Events emitted by [`search_workspace_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SearchWorkspaceResponse {
    /// Search input event, if any.
    pub query_event: Option<SearchQueryEvent>,
    /// Chrome toggle clicked this frame, if any.
    pub chrome_toggle: Option<SearchChromeToggle>,
    /// Retry or dismiss action emitted by the error banner.
    pub error_action: Option<ErrorBannerEvent>,
    /// User clicked the recovery button inside the empty state.
    pub empty_action: bool,
}

/// Renders an A+ desktop search workspace shell with single-row query chrome,
/// collapsible facet sidebar (modal drawer below `680pt`), optional preview
/// pane (`>= 900pt`), built-in loading/error/empty states and footer status line.
pub fn search_workspace_shell<F, R, P>(
    ui: &mut Ui,
    id: Id,
    state: &mut SearchWorkspaceState,
    query: &mut String,
    view: &SearchWorkspaceView<'_>,
    slots: SearchWorkspaceSlots<F, R, P>,
) -> SearchWorkspaceResponse
where
    F: FnOnce(&mut Ui),
    R: FnOnce(&mut Ui),
    P: FnOnce(&mut Ui),
{
    let palette = WorkbenchPalette::for_theme(state.theme);
    let tokens = ThemeTokens::for_density(state.density);
    let style = workbench_style(state.theme);
    let width = ui.ctx().content_rect().width();
    let wide = width >= WIDE_BREAKPOINT;
    let medium_or_wider = width >= MEDIUM_BREAKPOINT;
    let mut response = SearchWorkspaceResponse::default();

    ui.scope(|ui| {
        ui.set_style(style.clone());
        let chrome = ChromeMetrics { palette, tokens };
        render_chrome(ui, id, state, query, view, chrome, &mut response);

        Panel::bottom(id.with("status"))
            .exact_size(tokens.status_height)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::new(1.0, palette.border))
                    .inner_margin(Margin::symmetric(10, 0)),
            )
            .show(ui, |ui| status_line(ui, view.status));

        let modal_facets = render_facets(
            ui,
            id,
            state,
            medium_or_wider,
            view.facets_title,
            palette,
            slots.facets,
        );

        if view.preview_enabled && state.preview_open && wide {
            let closed = Panel::right(id.with("preview"))
                .default_size(320.0)
                .size_range(240.0..=520.0)
                .resizable(true)
                .frame(
                    Frame::new()
                        .fill(palette.sidebar)
                        .stroke(Stroke::new(1.0, palette.border))
                        .inner_margin(Margin::same(12)),
                )
                .show(ui, |ui| {
                    ScrollArea::vertical()
                        .id_salt(id.with("preview_scroll"))
                        .auto_shrink([false, false])
                        .show(ui, slots.preview);
                })
                .response
                .clicked_elsewhere();
            let _ = closed;
        }

        Frame::new()
            .fill(palette.canvas)
            .inner_margin(Margin::same(12))
            .show(ui, |ui| {
                ui.take_available_space();
                render_results_body(
                    ui,
                    id,
                    state.theme,
                    view.results_state,
                    slots.results,
                    &mut response,
                );
            });

        if let Some(facets_slot) = modal_facets {
            let modal = Modal::new(id.with("facets_modal"))
                .frame(Frame::popup(&style))
                .show(ui.ctx(), |ui| {
                    ui.set_style(style.clone());
                    ui.set_width(width.clamp(200.0, 320.0));
                    render_facets_inner(ui, id, view.facets_title, palette, facets_slot)
                });
            if modal.inner || modal.should_close() {
                state.facets_open = false;
            }
        }

        response
    })
    .inner
}

#[derive(Clone, Copy)]
struct ChromeMetrics {
    palette: WorkbenchPalette,
    tokens: ThemeTokens,
}

fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut SearchWorkspaceState,
    query: &mut String,
    view: &SearchWorkspaceView<'_>,
    chrome: ChromeMetrics,
    response: &mut SearchWorkspaceResponse,
) {
    let ChromeMetrics { palette, tokens } = chrome;
    Panel::top(id.with("chrome"))
        .exact_size(tokens.chrome_height)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::new(1.0, palette.border))
                .inner_margin(Margin::symmetric(10, 4)),
        )
        .show(ui, |ui| {
            ui.horizontal_centered(|ui| {
                if cfg!(target_os = "macos") && !ui.input(|i| i.viewport().fullscreen == Some(true))
                {
                    let inset = (80.0 - ui.cursor().left()).max(0.0);
                    if inset > 0.0 {
                        ui.add_space(inset);
                    }
                }
                if workbench_icon_button(
                    ui,
                    WorkbenchIcon::Sidebar,
                    "Toggle filters",
                    state.facets_open,
                )
                .clicked()
                {
                    state.facets_open = !state.facets_open;
                    response.chrome_toggle = Some(SearchChromeToggle::Facets);
                }
                let edit_width = (ui.available_width() - 120.0).clamp(120.0, 420.0);
                Frame::new()
                    .fill(palette.surface)
                    .stroke(Stroke::new(1.0, palette.border))
                    .corner_radius(CornerRadius::same(6))
                    .inner_margin(Margin::symmetric(8, 3))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let edit = ui.add(
                                TextEdit::singleline(query)
                                    .id(id.with("query"))
                                    .frame(Frame::NONE)
                                    .hint_text(view.placeholder)
                                    .desired_width((edit_width - 28.0).max(80.0)),
                            );
                            edit.widget_info(|| {
                                WidgetInfo::labeled(Role::TextInput, true, view.placeholder)
                            });
                            if edit.changed() {
                                response.query_event = Some(SearchQueryEvent::Changed);
                            }
                            if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                                response.query_event = Some(SearchQueryEvent::Submitted);
                            }
                            if !query.is_empty()
                                && workbench_icon_button(
                                    ui,
                                    WorkbenchIcon::Close,
                                    "Clear query",
                                    false,
                                )
                                .clicked()
                            {
                                query.clear();
                                response.query_event = Some(SearchQueryEvent::Cleared);
                            }
                        });
                    });
                window_actions(ui, |ui| {
                    let icon = match state.theme {
                        WorkbenchTheme::Dark => WorkbenchIcon::Sun,
                        WorkbenchTheme::Light => WorkbenchIcon::Moon,
                    };
                    if workbench_icon_button(ui, icon, "Toggle theme", false).clicked() {
                        state.theme = state.theme.toggled();
                        response.chrome_toggle = Some(SearchChromeToggle::Theme);
                        ui.ctx().request_repaint();
                    }
                    if view.preview_enabled
                        && workbench_icon_button(
                            ui,
                            WorkbenchIcon::Inspector,
                            "Toggle preview",
                            state.preview_open,
                        )
                        .clicked()
                    {
                        state.preview_open = !state.preview_open;
                        response.chrome_toggle = Some(SearchChromeToggle::Preview);
                    }
                });
            });
        });
}

fn render_facets<F: FnOnce(&mut Ui)>(
    ui: &mut Ui,
    id: Id,
    state: &mut SearchWorkspaceState,
    docked: bool,
    title: &str,
    palette: WorkbenchPalette,
    slot: F,
) -> Option<F> {
    if !state.facets_open {
        return None;
    }
    if docked {
        let closed = Panel::left(id.with("facets"))
            .default_size(220.0)
            .size_range(160.0..=360.0)
            .resizable(true)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::new(1.0, palette.border))
                    .inner_margin(Margin::same(10)),
            )
            .show(ui, |ui| render_facets_inner(ui, id, title, palette, slot))
            .inner;
        if closed {
            state.facets_open = false;
        }
        None
    } else {
        Some(slot)
    }
}

fn render_facets_inner(
    ui: &mut Ui,
    id: Id,
    title: &str,
    palette: WorkbenchPalette,
    slot: impl FnOnce(&mut Ui),
) -> bool {
    let mut close_clicked = false;
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(title)
                .size(12.0)
                .strong()
                .color(palette.muted),
        );
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if workbench_icon_button(ui, WorkbenchIcon::Close, "Close filters", false).clicked()
                {
                    close_clicked = true;
                }
            },
        );
    });
    ui.add_space(6.0);
    ScrollArea::vertical()
        .id_salt(id.with("facets_scroll"))
        .auto_shrink([false, false])
        .show(ui, slot);
    close_clicked
}

fn render_results_body(
    ui: &mut Ui,
    id: Id,
    theme: WorkbenchTheme,
    results_state: SearchResultsState<'_>,
    slot: impl FnOnce(&mut Ui),
    response: &mut SearchWorkspaceResponse,
) {
    match results_state {
        SearchResultsState::Loading { rows } => {
            loading_skeleton_rows(ui, theme, rows, 28.0);
        }
        SearchResultsState::Error {
            summary,
            detail,
            can_retry,
        } => {
            response.error_action =
                error_banner(ui, id.with("error"), theme, summary, detail, can_retry);
        }
        SearchResultsState::Empty {
            heading,
            detail,
            action_label,
        } => {
            if let Some(btn) = empty_state(ui, heading, detail, action_label)
                && btn.clicked()
            {
                response.empty_action = true;
            }
        }
        SearchResultsState::Ready => {
            ScrollArea::vertical()
                .id_salt(id.with("results_scroll"))
                .auto_shrink([false, false])
                .show(ui, slot);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status_line::StatusLevel;
    use eframe::egui::{Context, Event, Modifiers, Pos2, RawInput, Rect, Shape, vec2};

    fn key_press(key: Key) -> Event {
        Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }
    }

    fn collect_texts(shapes: &[eframe::egui::epaint::ClippedShape]) -> Vec<String> {
        shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Text(t) => Some(t.galley.text().to_owned()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn renders_loading_error_empty_and_ready_states_across_themes() {
        let status = StatusLine {
            label: "Ready",
            level: StatusLevel::Healthy,
            context: "Index ready",
            metadata: "120 docs",
        };
        let cases = [
            (
                SearchResultsState::Loading { rows: 3 },
                WorkbenchTheme::Dark,
                None,
            ),
            (
                SearchResultsState::Error {
                    summary: "Search timed out",
                    detail: Some("deadline exceeded"),
                    can_retry: true,
                },
                WorkbenchTheme::Light,
                Some("Search timed out"),
            ),
            (
                SearchResultsState::Empty {
                    heading: "No matches",
                    detail: "Try another term.",
                    action_label: Some("Clear filters"),
                },
                WorkbenchTheme::Dark,
                Some("No matches"),
            ),
            (
                SearchResultsState::Ready,
                WorkbenchTheme::Light,
                Some("Hit 1"),
            ),
        ];

        for (results_state, theme, expected_text) in cases {
            let ctx = Context::default();
            let mut state = SearchWorkspaceState {
                theme,
                ..Default::default()
            };
            let mut query = "rust".to_owned();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1024.0, 640.0))),
                    ..Default::default()
                },
                |ui| {
                    let _ = search_workspace_shell(
                        ui,
                        Id::unique("search_shell"),
                        &mut state,
                        &mut query,
                        &SearchWorkspaceView {
                            placeholder: "Search records...",
                            facets_title: "Filters",
                            preview_enabled: true,
                            results_state,
                            status,
                        },
                        SearchWorkspaceSlots {
                            facets: |ui: &mut Ui| {
                                ui.label("Facet A");
                            },
                            results: |ui: &mut Ui| {
                                ui.label("Hit 1");
                            },
                            preview: |ui: &mut Ui| {
                                ui.label("Preview Pane");
                            },
                        },
                    );
                },
            );
            out.textures_delta.clear();
            let texts = collect_texts(&out.shapes);
            assert!(texts.iter().any(|t| t == "Facet A"));
            assert!(texts.iter().any(|t| t == "Preview Pane"));
            if let Some(needle) = expected_text {
                assert!(texts.iter().any(|t| t == needle));
            }
        }
    }

    #[test]
    fn narrow_viewport_opens_facets_as_modal_and_escape_closes_it() {
        let status = StatusLine {
            label: "Ready",
            level: StatusLevel::Healthy,
            context: "Ready",
            metadata: "0 ms",
        };
        let ctx = Context::default();
        let mut state = SearchWorkspaceState::default();
        let mut query = String::new();
        let step = |state: &mut SearchWorkspaceState, query: &mut String, events| {
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(560.0, 600.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    let _ = search_workspace_shell(
                        ui,
                        Id::unique("narrow_search"),
                        state,
                        query,
                        &SearchWorkspaceView {
                            placeholder: "Search...",
                            facets_title: "Filters",
                            preview_enabled: true,
                            results_state: SearchResultsState::Ready,
                            status,
                        },
                        SearchWorkspaceSlots {
                            facets: |ui: &mut Ui| {
                                ui.label("Facet Drawer");
                            },
                            results: |ui: &mut Ui| {
                                ui.label("Result Row");
                            },
                            preview: |ui: &mut Ui| {
                                ui.label("Hidden Preview");
                            },
                        },
                    );
                },
            );
            out.textures_delta.clear();
            collect_texts(&out.shapes)
        };

        // Frame 1 sizes the modal; frame 2 paints its contents.
        let _ = step(&mut state, &mut query, vec![]);
        let open_texts = step(&mut state, &mut query, vec![]);
        assert!(open_texts.iter().any(|t| t == "Facet Drawer"));
        assert!(!open_texts.iter().any(|t| t == "Hidden Preview"));
        assert!(state.facets_open);

        let _ = step(&mut state, &mut query, vec![key_press(Key::Escape)]);
        assert!(!state.facets_open);
    }
}
