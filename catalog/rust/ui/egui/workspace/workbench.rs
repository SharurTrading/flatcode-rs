//! A composable desktop workbench with caller-owned state, events and content slots.

use eframe::egui::{Frame, Id, Margin, Modal, Panel, ScrollArea, Ui};

use crate::command_palette::{CommandPaletteState, WorkbenchCommand, command_palette};
use crate::document_tabs::{DocumentTab, TabEvent, document_tabs};
use crate::inspector_panel::inspector_panel;
use crate::navigation_list::NavGroup;
use crate::navigation_rail::navigation_rail;
use crate::navigation_sidebar::navigation_sidebar;
use crate::status_line::{StatusLine, status_line};
use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use crate::workbench_style::workbench_style;
use crate::workbench_titlebar::{TitlebarEvent, TitlebarView, workbench_titlebar};

/// Persistent workbench presentation state.
///
/// By default the workspace uses dark appearance, expanded navigation and a
/// closed inspector. The host owns documents, destinations and commands.
#[derive(Debug)]
pub struct WorkbenchState {
    /// Current light or dark appearance.
    pub theme: WorkbenchTheme,
    /// Whether to expand the navigation sidebar when space permits.
    pub sidebar_open: bool,
    /// Whether to display the inspector.
    pub inspector_open: bool,
    /// Palette query and visibility.
    pub palette: CommandPaletteState,
}

impl Default for WorkbenchState {
    fn default() -> Self {
        Self {
            theme: WorkbenchTheme::Dark,
            sidebar_open: true,
            inspector_open: false,
            palette: CommandPaletteState::default(),
        }
    }
}

/// Borrowed presentation supplied by the host for the current frame.
pub struct WorkbenchView<'a> {
    /// Application name shown in the titlebar.
    pub title: &'a str,
    /// Active workspace name.
    pub workspace: &'a str,
    /// Grouped navigation destinations with unique IDs.
    pub navigation: &'a [NavGroup<'a>],
    /// Active destination identifier.
    pub selected_navigation: Option<u64>,
    /// Open documents with unique IDs.
    pub tabs: &'a [DocumentTab<'a>],
    /// Active document identifier.
    pub active_tab: Option<u64>,
    /// Available commands with unique IDs.
    pub commands: &'a [WorkbenchCommand<'a>],
    /// Contextual inspector heading.
    pub inspector_title: &'a str,
    /// Footer labels and status.
    pub status: StatusLine<'a>,
    /// Whether this workbench receives global keyboard shortcuts.
    pub accept_shortcut: bool,
}

/// Host content rendered in the corresponding workbench regions.
///
/// All slots receive the selected workbench style. The main slot is always
/// rendered; the sidebar, inspector and toolbar slots are rendered when
/// their region is available.
pub struct WorkbenchSlots<M, S, I, T> {
    /// Scrollable main workspace content.
    pub main: M,
    /// Supplemental content below the expanded navigation.
    pub sidebar: S,
    /// Contextual inspector content.
    pub inspector: I,
    /// Supplemental titlebar actions on wide layouts.
    pub toolbar: T,
}

/// Host-handled interaction events emitted by a workbench.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkbenchResponse {
    /// Destination activation.
    pub navigate: Option<u64>,
    /// Document activation or close request.
    pub tab: Option<TabEvent>,
    /// Command activation.
    pub command: Option<u64>,
}

/// Renders a complete adaptive desktop shell within the supplied UI.
///
/// Chrome state changes are applied locally. The host handles returned
/// navigation, document and command events. Keep the workbench ID and all
/// item IDs stable and unique. The inspector becomes a modal on narrow
/// layouts; navigation becomes an icon rail. The main content is scrollable.
/// Host UI outside this scope retains its own styling.
pub fn workbench(
    ui: &mut Ui,
    id: Id,
    state: &mut WorkbenchState,
    view: &WorkbenchView<'_>,
    slots: WorkbenchSlots<
        impl FnOnce(&mut Ui),
        impl FnOnce(&mut Ui),
        impl FnOnce(&mut Ui),
        impl FnOnce(&mut Ui),
    >,
) -> WorkbenchResponse {
    ui.push_id(id, |ui| {
        let style = workbench_style(state.theme);
        ui.set_style(style.clone());
        let palette = WorkbenchPalette::for_theme(state.theme);
        let sidebar_frame = Frame::new()
            .fill(palette.sidebar)
            .inner_margin(Margin::same(12));
        let width = ui.available_width();
        render_chrome(ui, id, state, view, palette, slots.toolbar);
        let navigate = render_navigation(
            ui,
            id,
            state.sidebar_open && width >= 760.0,
            view,
            palette,
            slots.sidebar,
        );
        let mut modal_inspector = None;
        if state.inspector_open {
            if width >= 980.0 {
                let response = Panel::right(id.with("inspector"))
                    .default_size(260.0)
                    .size_range(190.0..=340.0)
                    .frame(sidebar_frame)
                    .show(ui, |ui| {
                        inspector_panel(ui, view.inspector_title, slots.inspector)
                    })
                    .inner;
                if response.close {
                    state.inspector_open = false;
                }
            } else {
                modal_inspector = Some(slots.inspector);
            }
        }
        let tab = render_documents(ui, id, view, palette);
        Frame::new()
            .fill(palette.canvas)
            .inner_margin(Margin::same(24))
            .show(ui, |ui| {
                ui.take_available_space();
                ScrollArea::vertical()
                    .id_salt(id.with("main"))
                    .auto_shrink([false, false])
                    .show(ui, slots.main);
            });
        if let Some(inspector) = modal_inspector {
            let response = Modal::new(id.with("inspector_modal"))
                .frame(Frame::popup(&style))
                .show(ui.ctx(), |ui| {
                    ui.set_style(style.clone());
                    ui.set_width(ui.ctx().content_rect().width().clamp(180.0, 340.0));
                    inspector_panel(ui, view.inspector_title, inspector).close
                });
            if response.inner || response.should_close() {
                state.inspector_open = false;
            }
        }
        let command = command_palette(
            ui.ctx(),
            id.with("palette"),
            &style,
            &mut state.palette,
            view.commands,
        );
        WorkbenchResponse {
            navigate,
            tab,
            command,
        }
    })
    .inner
}

fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut WorkbenchState,
    view: &WorkbenchView<'_>,
    palette: WorkbenchPalette,
    toolbar: impl FnOnce(&mut Ui),
) {
    let event = Panel::top(id.with("title"))
        .exact_size(52.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .inner_margin(Margin::symmetric(12, 8)),
        )
        .show(ui, |ui| {
            workbench_titlebar(
                ui,
                TitlebarView {
                    title: view.title,
                    workspace: view.workspace,
                    sidebar_open: state.sidebar_open,
                    inspector_open: state.inspector_open,
                    theme: state.theme,
                    accept_shortcut: view.accept_shortcut && !state.palette.is_open(),
                },
                toolbar,
            )
        })
        .inner;
    match event {
        Some(TitlebarEvent::ToggleTheme) => {
            state.theme = state.theme.toggled();
            ui.ctx().request_repaint();
        }
        Some(TitlebarEvent::ToggleSidebar) => state.sidebar_open = !state.sidebar_open,
        Some(TitlebarEvent::ToggleInspector) => state.inspector_open = !state.inspector_open,
        Some(TitlebarEvent::Search) => state.palette.open(),
        None => {}
    }
    Panel::bottom(id.with("status"))
        .exact_size(29.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .inner_margin(Margin::symmetric(11, 4)),
        )
        .show(ui, |ui| status_line(ui, view.status));
}

fn render_navigation(
    ui: &mut Ui,
    id: Id,
    expanded: bool,
    view: &WorkbenchView<'_>,
    palette: WorkbenchPalette,
    sidebar: impl FnOnce(&mut Ui),
) -> Option<u64> {
    if expanded {
        Panel::left(id.with("sidebar"))
            .default_size(232.0)
            .size_range(176.0..=290.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .inner_margin(Margin::same(12)),
            )
            .show(ui, |ui| {
                navigation_sidebar(
                    ui,
                    view.workspace,
                    view.navigation,
                    view.selected_navigation,
                    sidebar,
                )
            })
            .inner
    } else {
        Panel::left(id.with("rail"))
            .exact_size(48.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .inner_margin(Margin::same(7)),
            )
            .show(ui, |ui| {
                navigation_rail(ui, view.navigation, view.selected_navigation)
            })
            .inner
    }
}

fn render_documents(
    ui: &mut Ui,
    id: Id,
    view: &WorkbenchView<'_>,
    palette: WorkbenchPalette,
) -> Option<TabEvent> {
    if view.tabs.is_empty() {
        None
    } else {
        Panel::top(id.with("tabs"))
            .exact_size(42.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .inner_margin(Margin::symmetric(7, 5)),
            )
            .show(ui, |ui| {
                document_tabs(ui, id.with("documents"), view.tabs, view.active_tab)
            })
            .inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status_line::StatusLevel;
    use eframe::egui::{Context, Pos2, RawInput, Rect, vec2};

    #[test]
    fn renders_main_inspector_and_toolbar_and_adapts_sidebar_to_width() {
        let view = WorkbenchView {
            title: "Studio",
            workspace: "Example",
            navigation: &[],
            selected_navigation: None,
            tabs: &[],
            active_tab: None,
            commands: &[],
            inspector_title: "Details",
            status: StatusLine {
                label: "Ready",
                level: StatusLevel::Healthy,
                context: "Workspace",
                metadata: "UTF-8",
            },
            accept_shortcut: true,
        };
        let context = Context::default();
        let mut state = WorkbenchState {
            inspector_open: true,
            ..Default::default()
        };
        for (width, expanded) in [(1280.0, true), (640.0, false)] {
            let (mut main, mut sidebar, mut inspector, mut toolbar) = (false, false, false, false);
            context
                .run_ui(
                    RawInput {
                        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 720.0))),
                        ..Default::default()
                    },
                    |ui| {
                        let response = workbench(
                            ui,
                            Id::unique("workbench"),
                            &mut state,
                            &view,
                            WorkbenchSlots {
                                main: |ui: &mut Ui| {
                                    main = true;
                                    ui.label("Main");
                                },
                                sidebar: |ui: &mut Ui| {
                                    sidebar = true;
                                    ui.label("Sidebar");
                                },
                                inspector: |ui: &mut Ui| {
                                    inspector = true;
                                    ui.label("Inspection");
                                },
                                toolbar: |ui: &mut Ui| {
                                    toolbar = true;
                                    ui.label("Toolbar");
                                },
                            },
                        );
                        assert_eq!(response, WorkbenchResponse::default());
                    },
                )
                .textures_delta
                .clear();
            assert!(main && inspector && toolbar);
            assert_eq!(sidebar, expanded);
        }
    }
}
