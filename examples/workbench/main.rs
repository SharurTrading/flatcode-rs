//! Native interactive demonstration of the catalog workbench architecture.
//! Run with `cargo run --example workbench`.

#[path = "../../catalog/rust/ui/egui/chrome/command_launcher.rs"]
pub mod command_launcher;
#[path = "../../catalog/rust/ui/egui/navigation/command_palette.rs"]
pub mod command_palette;
#[path = "../../catalog/rust/ui/egui/workspace/document_tabs.rs"]
pub mod document_tabs;
#[path = "../../catalog/rust/ui/egui/inspector/inspector_panel.rs"]
pub mod inspector_panel;
#[path = "../../catalog/rust/ui/egui/navigation/navigation_list.rs"]
pub mod navigation_list;
#[path = "../../catalog/rust/ui/egui/navigation/navigation_rail.rs"]
pub mod navigation_rail;
#[path = "../../catalog/rust/ui/egui/navigation/navigation_sidebar.rs"]
pub mod navigation_sidebar;
#[path = "../../catalog/rust/ui/egui/workspace/page_header.rs"]
pub mod page_header;
#[path = "../../catalog/rust/ui/egui/chrome/status_line.rs"]
pub mod status_line;
#[path = "../../catalog/rust/ui/egui/chrome/window_chrome.rs"]
pub mod window_chrome;
#[path = "../../catalog/rust/ui/egui/workspace/workbench.rs"]
pub mod workbench;
#[path = "../../catalog/rust/ui/egui/theme/workbench_icon.rs"]
pub mod workbench_icon;
#[path = "../../catalog/rust/ui/egui/theme/workbench_palette.rs"]
pub mod workbench_palette;
#[path = "../../catalog/rust/ui/egui/theme/workbench_style.rs"]
pub mod workbench_style;
#[path = "../../catalog/rust/ui/egui/chrome/workbench_titlebar.rs"]
pub mod workbench_titlebar;

mod library;

use command_palette::WorkbenchCommand;
use eframe::egui::{Id, Ui};
use flatcode::application::catalog::{Catalog, Completion};
use library::{Library, Search};
use navigation_list::{NavGroup, NavItem};
use status_line::{StatusLevel, StatusLine};
use workbench::{WorkbenchSlots, WorkbenchState, WorkbenchView, workbench};
use workbench_icon::WorkbenchIcon;
use workbench_palette::WorkbenchPalette;

const ALL: u64 = 0;
const SHAPES: u64 = 1;
const ASYNC: u64 = 2;
const THEME: u64 = 3;
const INSPECT: u64 = 4;

const fn destination(
    id: u64,
    label: &'static str,
    detail: &'static str,
    icon: WorkbenchIcon,
) -> NavItem<'static> {
    NavItem {
        id,
        label,
        detail,
        icon,
    }
}

const BROWSE: [NavItem<'static>; 3] = [
    destination(
        SHAPES,
        "Architectures",
        "Start from a composed system",
        WorkbenchIcon::Dashboard,
    ),
    destination(
        ALL,
        "All components",
        "Browse every Rust module",
        WorkbenchIcon::Search,
    ),
    destination(
        ASYNC,
        "Async operations",
        "Modules that deliver results asynchronously",
        WorkbenchIcon::History,
    ),
];

const AREAS: [NavItem<'static>; 6] = [
    destination(10, "Backend", "backend", WorkbenchIcon::Folder),
    destination(11, "Data", "data", WorkbenchIcon::Folder),
    destination(12, "Runtime", "runtime", WorkbenchIcon::Folder),
    destination(13, "Search", "search", WorkbenchIcon::Folder),
    destination(14, "Storage", "storage", WorkbenchIcon::Folder),
    destination(15, "User interface", "ui", WorkbenchIcon::Folder),
];

struct Browser {
    shell: WorkbenchState,
    library: Library,
    filter: Search,
    commands: Vec<WorkbenchCommand<'static>>,
    total: String,
}

impl Browser {
    fn new(catalog: Catalog) -> Self {
        let mut commands: Vec<_> = BROWSE
            .iter()
            .chain(&AREAS)
            .map(|item| WorkbenchCommand {
                id: item.id,
                label: item.label,
                detail: "Browse",
                shortcut: "",
            })
            .collect();
        commands.extend([
            WorkbenchCommand {
                id: THEME,
                label: "Switch appearance",
                detail: "View",
                shortcut: "",
            },
            WorkbenchCommand {
                id: INSPECT,
                label: "Toggle inspector",
                detail: "View",
                shortcut: "",
            },
        ]);
        let mut library = Library::new(catalog);
        let total = format!("{} Rust components", library.count());
        let filter = Search::default();
        library.refresh(&filter);
        Self {
            shell: WorkbenchState {
                inspector_open: true,
                ..Default::default()
            },
            library,
            filter,
            commands,
            total,
        }
    }

    fn activate(&mut self, command: u64) {
        match command {
            THEME => self.shell.theme = self.shell.theme.toggled(),
            INSPECT => self.shell.inspector_open = !self.shell.inspector_open,
            _ => {
                self.filter = Search {
                    destination: command,
                    ..Default::default()
                };
                self.library.refresh(&self.filter);
            }
        }
    }
}

impl eframe::App for Browser {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let groups = [
            NavGroup {
                heading: "Library",
                items: &BROWSE,
            },
            NavGroup {
                heading: "Collections",
                items: &AREAS,
            },
        ];
        let colors = WorkbenchPalette::for_theme(self.shell.theme);
        let view = WorkbenchView {
            workspace: "Rust catalog",
            navigation: &groups,
            selected_navigation: Some(self.filter.destination),
            tabs: &[],
            active_tab: None,
            commands: &self.commands,
            inspector_title: "Component details",
            status: StatusLine {
                label: "Local catalog",
                level: StatusLevel::Healthy,
                context: &self.total,
                metadata: "Development fixtures · unpublished",
            },
            accept_shortcut: true,
        };
        let mut select = None;
        let mut refresh = false;
        let mut reset = false;
        let response = workbench(
            ui,
            Id::unique("browser"),
            &mut self.shell,
            &view,
            WorkbenchSlots {
                main: |ui: &mut Ui| {
                    refresh = self.filter.editor(ui);
                    select = self.library.results(ui, colors);
                },
                sidebar: |ui: &mut Ui| {
                    ui.separator();
                    ui.add_space(6.0);
                    ui.weak("Use the command palette to switch collections or appearance.");
                },
                inspector: |ui: &mut Ui| self.library.inspector(ui, colors),
                toolbar: |ui: &mut Ui| {
                    reset = ui.button("Reset filters").clicked();
                },
            },
        );
        if let Some(id) = response.command.or(response.navigate) {
            self.activate(id);
        } else if reset {
            self.activate(ALL);
        } else if refresh {
            self.library.refresh(&self.filter);
        } else if let Some(index) = select {
            self.library.selected = index;
            self.shell.inspector_open = true;
        }
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Flatcode · Rust catalog",
        eframe::NativeOptions {
            viewport: workbench::desktop_viewport()
                .with_inner_size([1330.0, 810.0])
                .with_min_inner_size([620.0, 440.0]),
            ..Default::default()
        },
        Box::new(|_| Ok(Box::new(Browser::new(Catalog::pilot()?)))),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn async_collection_and_folder_navigation_refresh_the_selected_contract() {
        let mut app = Browser::new(Catalog::pilot().expect("development catalog"));
        app.activate(ASYNC);
        assert!(app.library.count() > 0);
        app.activate(14);
        assert_eq!(app.filter.request().folder.as_deref(), Some("storage"));
        assert_eq!(app.filter.request().completion, None);
        assert_eq!(app.library.selected, 0);
    }
}
