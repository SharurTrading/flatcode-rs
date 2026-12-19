//! Document chrome and background save feedback for a caller-owned editor.

pub use crate::save_session::{LocalStore, Mutation, SaveSession, SaveStatus};
use crate::status_line::{StatusLevel, StatusLine, status_line};
pub use crate::window_chrome::desktop_viewport;
use crate::window_chrome::window_actions;
use crate::workbench_icon::{WorkbenchIcon, workbench_icon_button};
use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use crate::workbench_style::workbench_style;
use eframe::egui::{
    Button, Frame, Key, KeyboardShortcut, Margin, Modifiers, Panel, RichText, ScrollArea, Ui, vec2,
};
use std::time::Duration;

/// One document per stable parent UI. The host retains its draft and save session.
#[derive(Default)]
pub struct SaveWorkspace {
    /// Appearance scoped to this editor.
    pub theme: WorkbenchTheme,
    /// Set while another view or modal owns the save shortcut.
    pub shortcut_suspended: bool,
}

impl SaveWorkspace {
    /// Render the editor and report edits before handling Save or Command/Ctrl+S.
    /// Place window actions beside Save and local controls beside their fields.
    /// Return true from either callback on change. Encode a complete batch
    /// without I/O only on request. The host decides how to handle unsaved close.
    pub fn show<T>(
        &mut self,
        ui: &mut Ui,
        session: &mut SaveSession,
        draft: &mut T,
        actions: impl FnOnce(&mut Ui, &mut T) -> bool,
        edit: impl FnOnce(&mut Ui, &mut T) -> bool,
        encode: impl FnOnce(&T) -> Vec<Mutation>,
    ) {
        ui.scope(|ui| {
            ui.set_style(workbench_style(self.theme));
            let palette = WorkbenchPalette::for_theme(self.theme);
            let status = session.status();
            let shortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::S);
            let keyboard = !self.shortcut_suspended
                && ui.is_enabled()
                && ui.input_mut(|input| input.consume_shortcut(&shortcut));
            let (clicked, action_changed) =
                self.toolbar(ui, &status, palette, shortcut, |ui| actions(ui, draft));
            footer(ui, &status, palette);
            let margin = if ui.available_width() < 560.0 { 14 } else { 28 };
            let changed = Frame::new()
                .fill(palette.canvas)
                .inner_margin(margin)
                .show(ui, |ui| {
                    ui.take_available_space();
                    ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| edit(ui, draft))
                        .inner
                })
                .inner;
            if changed || action_changed {
                session.changed();
                ui.ctx().request_repaint();
            }
            if (clicked || keyboard) && can_save(&session.status()) {
                // A rejected submission leaves the draft intact and the status visible.
                let _ = session.try_save(encode(draft));
                ui.ctx().request_repaint();
            }
            if matches!(status, SaveStatus::Saving) {
                ui.ctx().request_repaint_after(Duration::from_millis(50));
            }
        });
    }

    fn toolbar(
        &mut self,
        ui: &mut Ui,
        status: &SaveStatus,
        palette: WorkbenchPalette,
        shortcut: KeyboardShortcut,
        actions: impl FnOnce(&mut Ui) -> bool,
    ) -> (bool, bool) {
        Panel::top(ui.scope_id().with("document_bar"))
            .exact_size(44.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .inner_margin(Margin::symmetric(12, 6)),
            )
            .show(ui, |ui| {
                window_actions(ui, |ui| {
                    let label = if matches!(status, SaveStatus::Failed(_)) {
                        "Retry"
                    } else {
                        "Save"
                    };
                    let enabled = can_save(status);
                    let text = RichText::new(label).strong();
                    let button = Button::new(if enabled {
                        text.color(palette.canvas)
                    } else {
                        text
                    })
                    .corner_radius(6)
                    .min_size(vec2(60.0, 28.0));
                    let button = if enabled {
                        button.fill(palette.accent)
                    } else {
                        button.frame_when_inactive(false)
                    };
                    let response = ui.add_enabled(enabled, button);
                    let clicked = response.clicked();
                    if !self.shortcut_suspended {
                        response.on_hover_text(ui.ctx().format_shortcut(&shortcut));
                    }
                    let icon = match self.theme {
                        WorkbenchTheme::Dark => WorkbenchIcon::Sun,
                        WorkbenchTheme::Light => WorkbenchIcon::Moon,
                    };
                    if workbench_icon_button(ui, icon, "Switch appearance", false).clicked() {
                        self.theme = self.theme.toggled();
                        ui.ctx().request_repaint();
                    }
                    (clicked, actions(ui))
                })
            })
            .inner
    }
}

fn can_save(status: &SaveStatus) -> bool {
    matches!(status, SaveStatus::Modified | SaveStatus::Failed(_))
}

fn footer(ui: &mut Ui, status: &SaveStatus, palette: WorkbenchPalette) {
    let (label, level, detail) = match status {
        SaveStatus::Clean(revision) => (
            "Up to date",
            StatusLevel::Healthy,
            format!("Revision {revision}"),
        ),
        SaveStatus::Modified => ("Unsaved changes", StatusLevel::Attention, String::new()),
        SaveStatus::Saving => ("Saving…", StatusLevel::Busy, String::new()),
        SaveStatus::Failed(error) => ("Save failed", StatusLevel::Attention, error.to_string()),
        SaveStatus::Uncertain(error) => (
            "Save uncertain · Reopen to check",
            StatusLevel::Attention,
            error.to_string(),
        ),
        SaveStatus::Interrupted => (
            "Save interrupted · Reopen to check",
            StatusLevel::Attention,
            String::new(),
        ),
    };
    Panel::bottom(ui.scope_id().with("save_status"))
        .exact_size(31.0)
        .frame(
            Frame::new()
                .fill(palette.sidebar)
                .inner_margin(Margin::symmetric(14, 5)),
        )
        .show(ui, |ui| {
            status_line(
                ui,
                StatusLine {
                    label,
                    level,
                    context: "Local journal",
                    metadata: &detail,
                },
            );
        })
        .response
        .on_hover_text(detail);
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Pos2, RawInput, Rect};
    use std::num::NonZeroU32;

    fn save_key(width: f32) -> RawInput {
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 480.0))),
            events: vec![Event::Key {
                key: Key::S,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::COMMAND,
            }],
            ..Default::default()
        }
    }

    #[test]
    fn shortcut_saves_the_edit_from_the_same_frame() {
        let path = std::env::temp_dir().join(format!(
            "flatcode-editor-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::File::create_new(&path).unwrap();
        let open = || LocalStore::open(&path, NonZeroU32::new(256).unwrap()).unwrap();
        let mut session = SaveSession::start(open()).unwrap();
        let mut workspace = SaveWorkspace::default();
        let mut draft = String::from("Outline");
        Context::default()
            .run_ui(save_key(960.0), |ui| {
                workspace.show(
                    ui,
                    &mut session,
                    &mut draft,
                    |_, _| false,
                    |_, note| {
                        note.push_str(" revised");
                        true
                    },
                    |note| {
                        vec![Mutation::Put {
                            key: b"note".to_vec(),
                            value: note.as_bytes().to_vec(),
                        }]
                    },
                );
            })
            .textures_delta
            .clear();
        assert!(matches!(session.finish(), SaveStatus::Clean(1)));
        assert_eq!(open().get(b"note"), Some(b"Outline revised".as_slice()));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_chrome_action_reaches_the_editor_and_the_same_save() {
        let path = std::env::temp_dir().join(format!(
            "flatcode-action-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::File::create_new(&path).unwrap();
        let open = || LocalStore::open(&path, NonZeroU32::new(256).unwrap()).unwrap();
        let mut session = SaveSession::start(open()).unwrap();
        let mut draft = String::new();
        Context::default()
            .run_ui(save_key(520.0), |ui| {
                SaveWorkspace::default().show(
                    ui,
                    &mut session,
                    &mut draft,
                    |ui, note| {
                        let action = ui.button("New note");
                        assert!(action.rect.bottom() <= 44.0);
                        note.push_str("Untitled");
                        true
                    },
                    |ui, note| {
                        assert_eq!(note, "Untitled");
                        assert!(ui.min_rect().top() >= 44.0);
                        false
                    },
                    |note| {
                        vec![Mutation::Put {
                            key: b"note".to_vec(),
                            value: note.as_bytes().to_vec(),
                        }]
                    },
                );
            })
            .textures_delta
            .clear();
        assert!(matches!(session.finish(), SaveStatus::Clean(1)));
        assert_eq!(open().get(b"note"), Some(b"Untitled".as_slice()));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_suspended_shortcut_leaves_the_compact_editor_dirty() {
        let path = std::env::temp_dir().join(format!(
            "flatcode-compact-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::File::create_new(&path).unwrap();
        let store = LocalStore::open(&path, NonZeroU32::new(256).unwrap()).unwrap();
        let mut session = SaveSession::start(store).unwrap();
        session.changed();
        let mut workspace = SaveWorkspace {
            shortcut_suspended: true,
            theme: WorkbenchTheme::Light,
        };
        let mut rendered = false;
        Context::default()
            .run_ui(save_key(320.0), |ui| {
                workspace.show(
                    ui,
                    &mut session,
                    &mut (),
                    |_, ()| false,
                    |ui, ()| {
                        rendered = true;
                        assert!(ui.available_width() > 200.0);
                        false
                    },
                    |()| panic!("inactive editor consumed the shortcut"),
                );
                assert!(ui.min_rect().right() <= 320.0);
            })
            .textures_delta
            .clear();
        assert!(rendered);
        assert!(matches!(session.finish(), SaveStatus::Modified));
        std::fs::remove_file(path).unwrap();
    }
}
