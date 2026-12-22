//! Declarative keyboard-navigable context menu model with groups and shortcut hints.

use crate::workbench_palette::{WorkbenchPalette, WorkbenchTheme};
use eframe::egui::{Button, RichText, Ui};

/// One item or separator in a [`context_menu_items`] menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ContextMenuEntry<'a> {
    /// Visual divider between logical action groups.
    Separator,
    /// Actionable or disabled command entry.
    Action {
        /// Stable unique action identifier.
        id: u64,
        /// Visible command label.
        label: &'a str,
        /// Optional right-aligned shortcut hint (e.g. `"⌘D"`).
        shortcut: Option<&'a str>,
        /// Whether this action is currently invocable.
        enabled: bool,
        /// Emphasize with error color for irreversible actions.
        destructive: bool,
    },
}

/// Renders declarative context menu entries inside an egui menu popup,
/// returning the activated action ID if clicked. Leading, duplicate and
/// trailing separators are automatically omitted.
pub fn context_menu_items(
    ui: &mut Ui,
    theme: WorkbenchTheme,
    entries: &[ContextMenuEntry<'_>],
) -> Option<u64> {
    let palette = WorkbenchPalette::for_theme(theme);
    let mut activated = None;
    let mut rendered_any = false;
    let mut pending_separator = false;

    for entry in entries {
        match *entry {
            ContextMenuEntry::Separator => {
                if rendered_any {
                    pending_separator = true;
                }
            }
            ContextMenuEntry::Action {
                id,
                label,
                shortcut,
                enabled,
                destructive,
            } => {
                if pending_separator {
                    ui.separator();
                    pending_separator = false;
                }
                rendered_any = true;
                let color = if !enabled {
                    palette.muted
                } else if destructive {
                    palette.error
                } else {
                    palette.text
                };
                ui.push_id(id, |ui| {
                    let mut button =
                        Button::new(RichText::new(label).color(color).size(13.0)).frame(false);
                    if let Some(hint) = shortcut {
                        button = button
                            .shortcut_text(RichText::new(hint).color(palette.muted).size(12.0));
                    }
                    if ui.add_enabled(enabled, button).clicked() {
                        activated = Some(id);
                        ui.close();
                    }
                });
            }
        }
    }

    activated
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[test]
    fn collapses_edge_separators_and_invokes_only_enabled_actions() {
        let entries = [
            ContextMenuEntry::Separator,
            ContextMenuEntry::Action {
                id: 1,
                label: "Duplicate",
                shortcut: Some("⌘D"),
                enabled: true,
                destructive: false,
            },
            ContextMenuEntry::Separator,
            ContextMenuEntry::Separator,
            ContextMenuEntry::Action {
                id: 2,
                label: "Delete",
                shortcut: None,
                enabled: false,
                destructive: true,
            },
            ContextMenuEntry::Separator,
        ];
        let ctx = Context::default();
        let draw = |events| {
            let mut got = None;
            let mut out = ctx.run_ui(
                RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(260.0, 180.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    got = context_menu_items(ui, WorkbenchTheme::Dark, &entries);
                },
            );
            out.textures_delta.clear();
            let separators = out
                .shapes
                .iter()
                .filter(|s| matches!(s.shape, Shape::LineSegment { .. }))
                .count();
            (got, separators)
        };

        let (initial, sep_count) = draw(vec![]);
        assert_eq!(initial, None);
        assert_eq!(sep_count, 1);

        let _ = draw(vec![key_press(Key::Tab)]);
        let (activated, _) = draw(vec![key_press(Key::Enter)]);
        assert_eq!(activated, Some(1));
    }
}
