//! Searchable keyboard shortcut reference using platform-aware formatting.

use eframe::egui::{
    Align, Frame, Id, KeyboardShortcut, Label, Layout, Modal, RichText, ScrollArea, TextEdit, Ui,
};

/// A help entry describing an actual host shortcut.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutEntry<'a> {
    /// Action description.
    pub label: &'a str,
    /// Shortcut rendered with the platform's key naming convention.
    pub shortcut: KeyboardShortcut,
}

/// A group of shortcut entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShortcutGroup<'a> {
    /// Group heading.
    pub title: &'a str,
    /// Shortcuts in display order.
    pub entries: &'a [ShortcutEntry<'a>],
}

/// Caller-owned visibility and search state.
#[derive(Debug, Default)]
pub struct ShortcutsDialogState {
    open: bool,
    query: String,
    focus_requested: bool,
}

impl ShortcutsDialogState {
    /// Opens a fresh shortcut reference.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.focus_requested = true;
    }

    /// Whether this help dialog is visible.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }
}

fn matches(query: &str, group: &str, label: &str) -> bool {
    let query = query.to_lowercase();
    let label = label.to_lowercase();
    let group = group.to_lowercase();
    query
        .split_whitespace()
        .all(|word| label.contains(word) || group.contains(word))
}

/// Displays a searchable shortcut reference, closing on Escape or dismissal.
///
/// The host supplies the actual keyboard bindings. The modal is informational:
/// listing a shortcut does not install or execute it.
pub fn shortcuts_dialog(
    ui: &mut Ui,
    id: Id,
    state: &mut ShortcutsDialogState,
    groups: &[ShortcutGroup<'_>],
) {
    if !state.is_open() {
        return;
    }
    let style = ui.style().clone();
    let response = Modal::new(id)
        .frame(Frame::popup(&style))
        .show(ui.ctx(), |ui| {
            ui.set_style(style);
            ui.set_width(
                ui.ctx()
                    .content_rect()
                    .width()
                    .mul_add(0.8, 0.0)
                    .clamp(140.0, 420.0),
            );
            ui.horizontal(|ui| {
                ui.heading("Keyboard shortcuts");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        ui.close();
                    }
                });
            });
            let edit = ui.add(
                TextEdit::singleline(&mut state.query)
                    .hint_text("Find a shortcut")
                    .desired_width(ui.available_width()),
            );
            if state.focus_requested {
                edit.request_focus();
                state.focus_requested = false;
            }
            ui.separator();
            ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                let mut any = false;
                for group in groups {
                    let mut heading = false;
                    for entry in group
                        .entries
                        .iter()
                        .filter(|entry| matches(&state.query, group.title, entry.label))
                    {
                        if !heading {
                            ui.label(RichText::new(group.title).small().strong().weak());
                            heading = true;
                        }
                        any = true;
                        ui.horizontal(|ui| {
                            ui.add(Label::new(entry.label).truncate());
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                ui.add(
                                    Label::new(
                                        RichText::new(ui.ctx().format_shortcut(&entry.shortcut))
                                            .monospace()
                                            .weak(),
                                    )
                                    .truncate(),
                                );
                            });
                        });
                    }
                }
                if !any {
                    ui.label("No matching shortcuts");
                }
            });
        });
    if response.should_close() {
        *state = ShortcutsDialogState::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Context, Event, Key, Modifiers, RawInput};

    #[test]
    fn search_matches_terms_across_group_and_entry_labels() {
        assert!(matches("FILES Open", "Files", "Open document"));
        assert!(!matches("save", "Files", "Open document"));
    }

    #[test]
    fn escape_closes_open_shortcuts_dialog() {
        let entry = ShortcutEntry {
            label: "Open",
            shortcut: KeyboardShortcut::new(Modifiers::COMMAND, Key::O),
        };
        let groups = [ShortcutGroup {
            title: "Files",
            entries: &[entry],
        }];
        let mut state = ShortcutsDialogState::default();
        state.open();
        let ctx = Context::default();
        for events in [
            vec![],
            vec![Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
        ] {
            ctx.run_ui(
                RawInput {
                    events,
                    ..Default::default()
                },
                |ui| shortcuts_dialog(ui, Id::unique("shortcuts"), &mut state, &groups),
            )
            .textures_delta
            .clear();
        }
        assert!(!state.is_open());
    }
}
