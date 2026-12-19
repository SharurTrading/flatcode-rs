//! Document chrome and background save feedback for a caller-owned editor.

pub use crate::save_session::{LocalStore, Mutation, SaveSession, SaveStatus};
use crate::status_line::{StatusLevel, StatusLine, status_line};
use crate::workbench_icon::{WorkbenchIcon, paint_workbench_icon, workbench_icon_button};
use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use crate::workbench_style::workbench_style;
use eframe::egui::{
    Align, Button, Frame, Key, KeyboardShortcut, Label, Layout, Margin, Modifiers, Panel, RichText,
    ScrollArea, Sense, Ui, vec2,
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
    /// Return true from edit whenever the draft changes. Encode a complete batch
    /// without I/O only on request. The host decides how to handle unsaved close.
    pub fn show<T>(
        &mut self,
        ui: &mut Ui,
        title: &str,
        session: &mut SaveSession,
        draft: &mut T,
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
            let clicked = self.toolbar(ui, title, &status, palette, shortcut);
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
            if changed {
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
        title: &str,
        status: &SaveStatus,
        palette: WorkbenchPalette,
        shortcut: KeyboardShortcut,
    ) -> bool {
        Panel::top(ui.scope_id().with("document_bar"))
            .exact_size(54.0)
            .frame(
                Frame::new()
                    .fill(palette.sidebar)
                    .inner_margin(Margin::symmetric(14, 10)),
            )
            .show(ui, |ui| {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let label = if matches!(status, SaveStatus::Failed(_)) {
                        "Retry"
                    } else {
                        "Save"
                    };
                    let text = if ui.available_width() >= 520.0 && !self.shortcut_suspended {
                        format!("{label}    {}", ui.ctx().format_shortcut(&shortcut))
                    } else {
                        label.to_owned()
                    };
                    let button = Button::new(RichText::new(text).strong().color(palette.canvas))
                        .fill(palette.accent)
                        .min_size(vec2(76.0, 30.0));
                    let clicked = ui.add_enabled(can_save(status), button).clicked();
                    let icon = match self.theme {
                        WorkbenchTheme::Dark => WorkbenchIcon::Sun,
                        WorkbenchTheme::Light => WorkbenchIcon::Moon,
                    };
                    if workbench_icon_button(ui, icon, "Switch appearance", false).clicked() {
                        self.theme = self.theme.toggled();
                        ui.ctx().request_repaint();
                    }
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                        let (rect, _) = ui.allocate_exact_size(vec2(19.0, 19.0), Sense::hover());
                        paint_workbench_icon(ui, rect, WorkbenchIcon::Document, palette.accent);
                        ui.add(Label::new(RichText::new(title).strong().size(16.0)).truncate());
                    });
                    clicked
                })
                .inner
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
        let path = std::env::temp_dir().join(format!("flatcode-editor-{}", std::process::id()));
        std::fs::File::create_new(&path).unwrap();
        let open = || LocalStore::open(&path, NonZeroU32::new(256).unwrap()).unwrap();
        let mut session = SaveSession::start(open()).unwrap();
        let mut workspace = SaveWorkspace::default();
        let mut draft = String::from("Outline");
        Context::default()
            .run_ui(save_key(960.0), |ui| {
                workspace.show(
                    ui,
                    "Notebook",
                    &mut session,
                    &mut draft,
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
    fn a_suspended_shortcut_leaves_the_compact_editor_dirty() {
        let path = std::env::temp_dir().join(format!("flatcode-compact-{}", std::process::id()));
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
                    "A long document title in a compact view",
                    &mut session,
                    &mut (),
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
