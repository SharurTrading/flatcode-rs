//! Desktop titlebar with command search and view controls.

use eframe::egui::{Align, Label, Layout, RichText, Ui};

use crate::command_launcher::command_launcher;
use crate::workbench_icon::{WorkbenchIcon, workbench_icon_button};
use crate::workbench_palette::WorkbenchTheme;

/// Caller-supplied titlebar data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitlebarView<'a> {
    /// Application title.
    pub title: &'a str,
    /// Workspace or current project.
    pub workspace: &'a str,
    /// Whether navigation is expanded.
    pub sidebar_open: bool,
    /// Whether the detail inspector is open.
    pub inspector_open: bool,
    /// Current appearance.
    pub theme: WorkbenchTheme,
    /// Whether the workbench may open search with a global shortcut.
    pub accept_shortcut: bool,
}

/// A view-control request from the titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitlebarEvent {
    /// Open the command palette.
    Search,
    /// Toggle navigation.
    ToggleSidebar,
    /// Toggle inspector.
    ToggleInspector,
    /// Switch appearance.
    ToggleTheme,
}

/// Displays a responsive application titlebar.
///
/// The title and command launch remain available on narrow workspaces; view
/// toggles become available as space permits.
pub fn workbench_titlebar(
    ui: &mut Ui,
    view: TitlebarView<'_>,
    toolbar: impl FnOnce(&mut Ui),
) -> Option<TitlebarEvent> {
    let compact = ui.available_width() < 600.0;
    let mut result = None;
    ui.horizontal(|ui| {
        if workbench_icon_button(
            ui,
            WorkbenchIcon::Sidebar,
            "Toggle navigation",
            view.sidebar_open,
        )
        .clicked()
        {
            result = Some(TitlebarEvent::ToggleSidebar);
        }
        ui.add(Label::new(RichText::new(view.title).strong().size(16.0)).truncate());
        if !compact {
            ui.separator();
            ui.add(Label::new(RichText::new(view.workspace).weak()).truncate());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (theme_icon, label) = match view.theme {
                WorkbenchTheme::Dark => (WorkbenchIcon::Sun, "Switch to light mode"),
                WorkbenchTheme::Light => (WorkbenchIcon::Moon, "Switch to dark mode"),
            };
            if workbench_icon_button(ui, theme_icon, label, false).clicked() {
                result = Some(TitlebarEvent::ToggleTheme);
            }
            if workbench_icon_button(
                ui,
                WorkbenchIcon::Inspector,
                "Toggle inspector",
                view.inspector_open,
            )
            .clicked()
            {
                result = Some(TitlebarEvent::ToggleInspector);
            }
            if !compact {
                toolbar(ui);
                ui.separator();
            }
            if command_launcher(ui, view.accept_shortcut).requested {
                result = Some(TitlebarEvent::Search);
            }
        });
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn command_shortcut_requests_search_and_renders_slot() {
        let context = Context::default();
        let mut result = None;
        let mut shown = false;
        context
            .run_ui(
                RawInput {
                    events: vec![Event::Key {
                        key: Key::K,
                        physical_key: None,
                        pressed: true,
                        repeat: false,
                        modifiers: Modifiers::COMMAND,
                    }],
                    ..Default::default()
                },
                |ui| {
                    result = workbench_titlebar(
                        ui,
                        TitlebarView {
                            title: "Studio",
                            workspace: "Example",
                            sidebar_open: true,
                            inspector_open: true,
                            theme: WorkbenchTheme::Dark,
                            accept_shortcut: true,
                        },
                        |_| shown = true,
                    );
                },
            )
            .textures_delta
            .clear();
        assert!(shown);
        assert_eq!(result, Some(TitlebarEvent::Search));
    }
}
