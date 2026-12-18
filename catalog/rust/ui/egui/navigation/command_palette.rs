//! A modal, keyboard-operated command palette with case-insensitive search.

use eframe::egui::{
    Context, Frame, Id, Key, Label, Modal, Modifiers, RichText, ScrollArea, Style, TextEdit, Ui,
    vec2,
};

/// Available host command and its searchable presentation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkbenchCommand<'a> {
    /// Stable unique command identifier.
    pub id: u64,
    /// Visible command name.
    pub label: &'a str,
    /// Searchable explanation or group.
    pub detail: &'a str,
    /// Display-only shortcut hint.
    pub shortcut: &'a str,
}

/// Caller-owned palette state. It starts closed with an empty query.
#[derive(Debug, Default)]
pub struct CommandPaletteState {
    open: bool,
    query: String,
    cursor: Option<usize>,
    focus_requested: bool,
}

impl CommandPaletteState {
    /// Opens a fresh palette and requests search field focus.
    pub fn open(&mut self) {
        self.open = true;
        self.query.clear();
        self.cursor = None;
        self.focus_requested = true;
    }

    /// Dismisses the palette and clears transient selection.
    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// Whether the palette is visible.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.open
    }

    /// Current search query.
    #[must_use]
    pub fn query(&self) -> &str {
        &self.query
    }

    fn navigate(&mut self, count: usize, up: bool, down: bool) {
        self.cursor = if count == 0 {
            None
        } else {
            let last = count.saturating_sub(1);
            let current = self.cursor.unwrap_or(0).min(last);
            Some(if down {
                current.saturating_add(1).min(last)
            } else if up {
                current.saturating_sub(1)
            } else {
                current
            })
        };
    }
}

fn matching_commands<'a>(
    commands: &'a [WorkbenchCommand<'_>],
    query: &str,
) -> Vec<&'a WorkbenchCommand<'a>> {
    let query = query.to_lowercase();
    commands
        .iter()
        .filter(|command| {
            let label = command.label.to_lowercase();
            let detail = command.detail.to_lowercase();
            query
                .split_whitespace()
                .all(|word| label.contains(word) || detail.contains(word))
        })
        .collect()
}

fn palette_contents(
    ui: &mut Ui,
    state: &mut CommandPaletteState,
    commands: &[WorkbenchCommand<'_>],
) -> Option<u64> {
    let width = ui.ctx().content_rect().width().clamp(180.0, 480.0);
    ui.set_width(width);
    ui.label(RichText::new("Command palette").strong().size(18.0));
    let (up, down, enter) = ui.input_mut(|input| {
        (
            input.consume_key(Modifiers::NONE, Key::ArrowUp),
            input.consume_key(Modifiers::NONE, Key::ArrowDown),
            input.consume_key(Modifiers::NONE, Key::Enter),
        )
    });
    let edit = ui.add(
        TextEdit::singleline(&mut state.query)
            .hint_text("Search commands…")
            .desired_width(width),
    );
    if state.focus_requested {
        edit.request_focus();
        state.focus_requested = false;
    }
    if edit.changed() {
        state.cursor = None;
    }
    let matches = matching_commands(commands, &state.query);
    state.navigate(matches.len(), up, down);
    ui.separator();
    let mut activated = if enter {
        state
            .cursor
            .and_then(|index| matches.get(index))
            .map(|command| command.id)
    } else {
        None
    };
    if matches.is_empty() {
        ui.label(RichText::new("No matching commands").weak());
        ui.label(
            RichText::new("Try a different name or description.")
                .small()
                .weak(),
        );
    }
    ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
        for (index, command) in matches.iter().enumerate() {
            let selected = state.cursor == Some(index);
            let response = ui
                .push_id(command.id, |ui| {
                    ui.horizontal(|ui| {
                        ui.add(
                            eframe::egui::Button::selectable(selected, command.label)
                                .min_size(vec2(160.0, 30.0))
                                .truncate(),
                        )
                        .on_hover_text(command.detail)
                    })
                    .inner
                })
                .inner;
            if selected && (up || down) {
                response.scroll_to_me(None);
            }
            if response.clicked() {
                activated = Some(command.id);
            }
            ui.add(
                Label::new(
                    RichText::new(format!("{}   {}", command.detail, command.shortcut))
                        .small()
                        .weak(),
                )
                .truncate(),
            );
        }
    });
    ui.separator();
    ui.label(
        RichText::new("↑ ↓  Navigate     Enter  Run     Esc  Close")
            .small()
            .weak(),
    );
    activated
}

/// Shows a modal command search when open and emits at most one command per invocation.
///
/// Searches every whitespace-separated word in the command name or description.
/// Arrow keys navigate matches, Enter runs the selected command, Escape and
/// clicks outside the modal dismiss it. The supplied style applies only to
/// the modal and does not change the host context's styling.
pub fn command_palette(
    ctx: &Context,
    id: Id,
    style: &Style,
    state: &mut CommandPaletteState,
    commands: &[WorkbenchCommand<'_>],
) -> Option<u64> {
    if !state.is_open() {
        return None;
    }
    let response = Modal::new(id).frame(Frame::popup(style)).show(ctx, |ui| {
        ui.set_style(style.to_owned());
        palette_contents(ui, state, commands)
    });
    let event = response.inner;
    if event.is_some() || response.should_close() {
        state.close();
    }
    event
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, RawInput};

    fn commands() -> [WorkbenchCommand<'static>; 3] {
        [
            WorkbenchCommand {
                id: 1,
                label: "Open File",
                detail: "Workspace",
                shortcut: "Ctrl+O",
            },
            WorkbenchCommand {
                id: 2,
                label: "New File",
                detail: "Workspace",
                shortcut: "",
            },
            WorkbenchCommand {
                id: 3,
                label: "Settings",
                detail: "Preferences",
                shortcut: "",
            },
        ]
    }

    #[test]
    fn matching_ignores_case_and_requires_all_terms() {
        let commands = commands();
        let found = matching_commands(&commands, "WORKSPACE file");
        assert_eq!(
            found.iter().map(|command| command.id).collect::<Vec<_>>(),
            [1, 2]
        );
        assert_eq!(
            matching_commands(&commands, "missing"),
            [] as [&WorkbenchCommand<'_>; 0]
        );
    }

    #[test]
    fn cursor_stays_within_matches_and_clears_for_empty_results() {
        let mut state = CommandPaletteState::default();
        state.open();
        state.navigate(2, true, false);
        assert_eq!(state.cursor, Some(0));
        state.navigate(2, false, true);
        state.navigate(2, false, true);
        assert_eq!(state.cursor, Some(1));
        state.navigate(0, false, true);
        assert_eq!(state.cursor, None);
    }

    #[test]
    fn escape_closes_palette_without_activating_command() {
        let commands = commands();
        let mut state = CommandPaletteState::default();
        state.open();
        let ctx = Context::default();
        ctx.run_ui(RawInput::default(), |ui| {
            assert_eq!(
                command_palette(
                    ui.ctx(),
                    Id::unique("palette"),
                    ui.style(),
                    &mut state,
                    &commands
                ),
                None
            );
        })
        .textures_delta
        .clear();
        assert!(state.is_open());
        ctx.run_ui(
            RawInput {
                events: vec![Event::Key {
                    key: Key::Escape,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                }],
                ..Default::default()
            },
            |ui| {
                assert_eq!(
                    command_palette(
                        ui.ctx(),
                        Id::unique("palette"),
                        ui.style(),
                        &mut state,
                        &commands
                    ),
                    None
                );
            },
        )
        .textures_delta
        .clear();
        assert!(!state.is_open());
    }
}
