//! IDE-style collapsible tree explorer shell with adaptive sidebar and tool drawer.

pub use crate::window_chrome::desktop_viewport;
use crate::{
    status_line::{StatusLine, status_line},
    theme_tokens::{ThemeTokens, UiDensity},
    tool_drawer::tool_drawer,
    window_chrome::window_actions,
    workbench_icon::{WorkbenchIcon, workbench_icon_button},
    workbench_palette::{WorkbenchPalette, WorkbenchTheme},
    workbench_style::workbench_style,
};
use eframe::egui::{Frame, Id, Margin, Modal, Panel, RichText, ScrollArea, Stroke, Ui};

/// Host-owned UI state for [`tree_explorer_shell`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TreeExplorerState {
    /// Active light or dark theme.
    pub theme: WorkbenchTheme,
    /// Visual density preset controlling chrome, row and status metrics.
    pub density: UiDensity,
    /// Whether the left tree sidebar (or narrow modal) is visible.
    pub sidebar_open: bool,
    /// Whether the optional bottom drawer is open.
    pub drawer_open: bool,
}

impl Default for TreeExplorerState {
    fn default() -> Self {
        Self {
            theme: WorkbenchTheme::Dark,
            density: UiDensity::Comfortable,
            sidebar_open: true,
            drawer_open: false,
        }
    }
}

/// Borrowed inputs rendered by [`tree_explorer_shell`].
pub struct TreeExplorerView<'a> {
    /// Heading displayed above the collapsible left tree sidebar.
    pub sidebar_title: &'a str,
    /// Whether the optional bottom drawer slot and toggle button are enabled.
    pub drawer_enabled: bool,
    /// Footer status-line content.
    pub status: StatusLine<'a>,
}

/// Content slots supplied to [`tree_explorer_shell`].
pub struct TreeExplorerSlots<S, M, D> {
    /// Left collapsible tree explorer content.
    pub sidebar: S,
    /// Primary workspace content slot.
    pub main: M,
    /// Optional bottom drawer content slot.
    pub drawer: D,
}

/// Events emitted by [`tree_explorer_shell`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TreeExplorerResponse {
    /// Theme toggle was clicked and already applied to `state.theme`.
    pub theme_toggled: bool,
    /// Sidebar toggle was clicked and already applied to `state.sidebar_open`.
    pub sidebar_toggled: bool,
    /// Drawer toggle was clicked and already applied to `state.drawer_open`.
    pub drawer_toggled: bool,
}

/// Renders an IDE-style collapsible explorer shell: single-row window chrome
/// (no app name, sidebar/drawer/theme toggles), resizable left tree sidebar
/// (collapsing into an Escape-dismissible modal below 760pt), main content slot,
/// optional bottom drawer and bottom status line.
pub fn tree_explorer_shell(
    ui: &mut Ui,
    id: Id,
    state: &mut TreeExplorerState,
    view: &TreeExplorerView<'_>,
    slots: TreeExplorerSlots<impl FnOnce(&mut Ui), impl FnOnce(&mut Ui), impl FnOnce(&mut Ui)>,
) -> TreeExplorerResponse {
    ui.push_id(id, |ui| {
        let style = workbench_style(state.theme);
        ui.set_style(style.clone());
        let palette = WorkbenchPalette::for_theme(state.theme);
        let tokens = ThemeTokens::for_density(state.density);
        let mut response = TreeExplorerResponse::default();
        let wide = ui.available_width() >= 760.0;

        render_chrome(
            ui,
            id,
            state,
            view.drawer_enabled,
            palette,
            tokens,
            &mut response,
        );
        Panel::bottom(id.with("status"))
            .exact_size(tokens.status_height)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .stroke(Stroke::new(tokens.border_width, palette.border))
                    .inner_margin(Margin::symmetric(12, 3)),
            )
            .show(ui, |ui| status_line(ui, view.status));

        let modal_sidebar = render_sidebar(
            ui,
            id,
            state,
            &SidebarChrome {
                wide,
                title: view.sidebar_title,
                palette,
                tokens,
            },
            slots.sidebar,
        );

        Frame::new()
            .fill(palette.canvas)
            .inner_margin(Margin::same(0))
            .show(ui, |ui| {
                let drawer_open = view.drawer_enabled && state.drawer_open;
                let _ = tool_drawer(
                    ui,
                    id.with("bottom_drawer"),
                    drawer_open,
                    slots.drawer,
                    |ui| {
                        Frame::new()
                            .fill(palette.canvas)
                            .inner_margin(Margin::same(12))
                            .show(ui, |ui| {
                                ui.take_available_space();
                                (slots.main)(ui);
                            });
                    },
                );
            });

        if let Some(slot) = modal_sidebar {
            let modal = Modal::new(id.with("sidebar_modal"))
                .frame(Frame::popup(&style))
                .show(ui.ctx(), |ui| {
                    ui.set_style(style.clone());
                    ui.set_width(ui.ctx().content_rect().width().clamp(200.0, 320.0));
                    render_sidebar_inner(ui, id, view.sidebar_title, palette, slot)
                });
            if modal.inner || modal.should_close() {
                state.sidebar_open = false;
            }
        }

        response
    })
    .inner
}

fn render_chrome(
    ui: &mut Ui,
    id: Id,
    state: &mut TreeExplorerState,
    drawer_enabled: bool,
    palette: WorkbenchPalette,
    tokens: ThemeTokens,
    response: &mut TreeExplorerResponse,
) {
    Panel::top(id.with("chrome"))
        .exact_size(tokens.chrome_height)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .stroke(Stroke::new(tokens.border_width, palette.border))
                .inner_margin(Margin::symmetric(10, 4)),
        )
        .show(ui, |ui| {
            window_actions(ui, |ui| {
                let theme_icon = match state.theme {
                    WorkbenchTheme::Dark => WorkbenchIcon::Sun,
                    WorkbenchTheme::Light => WorkbenchIcon::Moon,
                };
                if workbench_icon_button(ui, theme_icon, "Toggle theme", false).clicked() {
                    state.theme = state.theme.toggled();
                    response.theme_toggled = true;
                    ui.ctx().request_repaint();
                }
                if drawer_enabled
                    && workbench_icon_button(
                        ui,
                        WorkbenchIcon::Terminal,
                        "Toggle drawer",
                        state.drawer_open,
                    )
                    .clicked()
                {
                    state.drawer_open = !state.drawer_open;
                    response.drawer_toggled = true;
                }
                if workbench_icon_button(
                    ui,
                    WorkbenchIcon::Sidebar,
                    "Toggle sidebar",
                    state.sidebar_open,
                )
                .clicked()
                {
                    state.sidebar_open = !state.sidebar_open;
                    response.sidebar_toggled = true;
                }
            });
        });
}

struct SidebarChrome<'a> {
    wide: bool,
    title: &'a str,
    palette: WorkbenchPalette,
    tokens: ThemeTokens,
}

fn render_sidebar<S: FnOnce(&mut Ui)>(
    ui: &mut Ui,
    id: Id,
    state: &mut TreeExplorerState,
    chrome: &SidebarChrome<'_>,
    slot: S,
) -> Option<S> {
    if !state.sidebar_open {
        return None;
    }
    if chrome.wide {
        let closed = Panel::left(id.with("sidebar"))
            .default_size(250.0)
            .size_range(180.0..=380.0)
            .resizable(true)
            .frame(
                Frame::new()
                    .fill(chrome.palette.sidebar)
                    .stroke(Stroke::new(
                        chrome.tokens.border_width,
                        chrome.palette.border,
                    ))
                    .inner_margin(Margin::same(10)),
            )
            .show(ui, |ui| {
                render_sidebar_inner(ui, id, chrome.title, chrome.palette, slot)
            })
            .inner;
        if closed {
            state.sidebar_open = false;
        }
        None
    } else {
        Some(slot)
    }
}

fn render_sidebar_inner(
    ui: &mut Ui,
    id: Id,
    title: &str,
    palette: WorkbenchPalette,
    slot: impl FnOnce(&mut Ui),
) -> bool {
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).strong().size(13.0).color(palette.text));
        ui.with_layout(
            eframe::egui::Layout::right_to_left(eframe::egui::Align::Center),
            |ui| {
                if workbench_icon_button(ui, WorkbenchIcon::Close, "Close sidebar", false).clicked()
                {
                    close = true;
                }
            },
        );
    });
    ui.add_space(6.0);
    ScrollArea::vertical()
        .id_salt(id.with("sidebar_scroll"))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            slot(ui);
        });
    close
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
    fn mounts_sidebar_and_drawer_on_wide_and_closes_modal_sidebar_on_escape() {
        let status = StatusLine {
            label: "Ready",
            level: StatusLevel::Healthy,
            context: "Main",
            metadata: "UTF-8",
        };
        let ctx = Context::default();
        let mut state = TreeExplorerState {
            theme: WorkbenchTheme::Dark,
            density: UiDensity::Compact,
            sidebar_open: true,
            drawer_open: false,
        };
        let step = |state: &mut TreeExplorerState, width, events| {
            let mut resp = TreeExplorerResponse::default();
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 640.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    resp = tree_explorer_shell(
                        ui,
                        Id::unique("tree_shell"),
                        state,
                        &TreeExplorerView {
                            sidebar_title: "Explorer",
                            drawer_enabled: true,
                            status,
                        },
                        TreeExplorerSlots {
                            sidebar: |ui: &mut Ui| {
                                ui.label("Tree node");
                            },
                            main: |ui: &mut Ui| {
                                ui.label("Editor body");
                            },
                            drawer: |ui: &mut Ui| {
                                ui.label("Output log");
                            },
                        },
                    );
                },
            );
            out.textures_delta.clear();
            (resp, collect_texts(&out.shapes))
        };

        let (_, wide_closed) = step(&mut state, 1024.0, vec![]);
        assert!(wide_closed.iter().any(|t| t == "Tree node"));
        assert!(wide_closed.iter().any(|t| t == "Editor body"));
        assert!(wide_closed.iter().any(|t| t == "Ready"));
        assert!(!wide_closed.iter().any(|t| t == "Output log"));

        state.drawer_open = true;
        let (_, wide_open) = step(&mut state, 1024.0, vec![]);
        assert!(wide_open.iter().any(|t| t == "Output log"));

        // Narrow viewport renders sidebar as modal and Escape closes it.
        let _ = step(&mut state, 600.0, vec![]);
        let (_, narrow_texts) = step(&mut state, 600.0, vec![]);
        assert!(narrow_texts.iter().any(|t| t == "Tree node"));
        assert!(narrow_texts.iter().any(|t| t == "Editor body"));

        let _ = step(&mut state, 600.0, vec![key_press(Key::Escape)]);
        assert!(!state.sidebar_open);
    }

    #[test]
    fn theme_toggle_flips_theme_via_keyboard() {
        let ctx = Context::default();
        let mut state = TreeExplorerState::default();
        let status = StatusLine {
            label: "Idle",
            level: StatusLevel::Neutral,
            context: "Repo",
            metadata: "",
        };
        let step = |state: &mut TreeExplorerState, events| {
            let mut resp = TreeExplorerResponse::default();
            ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(900.0, 540.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    resp = tree_explorer_shell(
                        ui,
                        Id::unique("tree_theme"),
                        state,
                        &TreeExplorerView {
                            sidebar_title: "Files",
                            drawer_enabled: false,
                            status,
                        },
                        TreeExplorerSlots {
                            sidebar: |ui: &mut Ui| {
                                ui.label("Root");
                            },
                            main: |ui: &mut Ui| {
                                ui.label("Canvas");
                            },
                            drawer: |_ui: &mut Ui| {},
                        },
                    );
                },
            )
            .textures_delta
            .clear();
            resp
        };

        let _ = step(&mut state, vec![]);
        let _ = step(&mut state, vec![key_press(Key::Tab)]);
        let toggled = step(&mut state, vec![key_press(Key::Enter)]);
        assert!(toggled.theme_toggled);
        assert_eq!(state.theme, WorkbenchTheme::Light);
    }
}
