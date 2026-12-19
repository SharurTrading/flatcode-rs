//! Exact keyboard binding collisions within a caller-defined command scope.
use eframe::egui::KeyboardShortcut;
/// One configured command shortcut.
#[derive(Clone, Copy, Debug)]
pub struct BindingEntry {
    /// Command identity.
    pub command: u64,
    /// Scope in which the shortcut is active.
    pub scope: u64,
    /// Configured shortcut.
    pub shortcut: KeyboardShortcut,
}
/// Pair of entries that conflict in one scope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BindingConflict {
    /// Earlier command.
    pub first: u64,
    /// Later command.
    pub second: u64,
    /// Shared scope.
    pub scope: u64,
}
/// Reports each conflicting pair in input order, ignoring distinct scopes.
#[must_use]
pub fn keybinding_conflicts(entries: &[BindingEntry]) -> Vec<BindingConflict> {
    entries
        .iter()
        .enumerate()
        .flat_map(|(index, first)| {
            entries
                .iter()
                .skip(index.saturating_add(1))
                .filter_map(move |second| {
                    (first.scope == second.scope
                        && first.shortcut == second.shortcut
                        && first.command != second.command)
                        .then_some(BindingConflict {
                            first: first.command,
                            second: second.command,
                            scope: first.scope,
                        })
                })
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Key, Modifiers};
    #[test]
    fn shared_shortcut_conflicts_only_within_the_same_scope() {
        let shortcut = KeyboardShortcut::new(Modifiers::COMMAND, Key::K);
        let entries = [
            BindingEntry {
                command: 1,
                scope: 10,
                shortcut,
            },
            BindingEntry {
                command: 2,
                scope: 20,
                shortcut,
            },
            BindingEntry {
                command: 3,
                scope: 10,
                shortcut,
            },
            BindingEntry {
                command: 4,
                scope: 10,
                shortcut: KeyboardShortcut::new(Modifiers::ALT, Key::K),
            },
        ];
        assert_eq!(
            keybinding_conflicts(&entries),
            [BindingConflict {
                first: 1,
                second: 3,
                scope: 10
            }]
        );
    }
}
