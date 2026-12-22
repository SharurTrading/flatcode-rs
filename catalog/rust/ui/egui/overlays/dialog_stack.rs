//! Bounded modal/dialog stack ensuring only the topmost layer owns Escape and confirm.

use eframe::egui::Id;

/// One active modal or dialog layer inside [`DialogStack`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogEntry {
    /// Stable unique dialog identifier.
    pub id: Id,
    /// Optional widget ID to refocus when this dialog closes.
    pub restore_focus_to: Option<Id>,
    /// Whether Escape may dismiss this layer.
    pub dismissible: bool,
}

/// Outcome of calling [`DialogStack::push`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogPushOutcome {
    /// New layer pushed onto the top of the stack.
    Pushed,
    /// Existing layer with the same ID was moved to the top without duplicating.
    Promoted,
    /// Stack is already at `max_depth`; entry was not added.
    Full,
}

/// Outcome of attempting to confirm a dialog by ID.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogConfirmOutcome {
    /// Caller holds the top layer and may execute confirmation.
    Allowed(Id),
    /// Requested layer is absent or occluded by a newer dialog.
    Blocked,
}

/// Bounded stack enforcing top-only Escape dismissal, top-only confirmation,
/// ID deduplication and focus restoration metadata on pop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DialogStack {
    max_depth: usize,
    layers: Vec<DialogEntry>,
}

impl DialogStack {
    /// Creates an empty dialog stack allowing up to `max_depth` simultaneous layers.
    #[must_use]
    pub const fn new(max_depth: usize) -> Self {
        Self {
            max_depth,
            layers: Vec::new(),
        }
    }

    /// Maximum simultaneous layers permitted.
    #[must_use]
    pub const fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// Number of open layers.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.layers.len()
    }

    /// Whether no dialogs are currently open.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.layers.is_empty()
    }

    /// Currently active topmost dialog, if any.
    #[must_use]
    pub fn top(&self) -> Option<DialogEntry> {
        self.layers.last().copied()
    }

    /// Ordered stack from bottom-most to top-most layer.
    #[must_use]
    pub fn entries(&self) -> &[DialogEntry] {
        &self.layers
    }

    /// Returns true if `id` is currently anywhere in the stack.
    #[must_use]
    pub fn contains(&self, id: Id) -> bool {
        self.layers.iter().any(|entry| entry.id == id)
    }

    /// Returns true only when `id` is the topmost active layer.
    #[must_use]
    pub fn is_top(&self, id: Id) -> bool {
        self.layers.last().is_some_and(|entry| entry.id == id)
    }

    /// Pushes `entry`, promoting duplicates instead of creating duplicate layers
    /// and refusing new entries when `max_depth` is reached.
    pub fn push(&mut self, entry: DialogEntry) -> DialogPushOutcome {
        if let Some(pos) = self.layers.iter().position(|item| item.id == entry.id) {
            self.layers.remove(pos);
            self.layers.push(entry);
            return DialogPushOutcome::Promoted;
        }
        if self.layers.len() >= self.max_depth {
            return DialogPushOutcome::Full;
        }
        self.layers.push(entry);
        DialogPushOutcome::Pushed
    }

    /// Unconditionally pops the topmost dialog, returning its metadata for focus restoration.
    pub fn pop(&mut self) -> Option<DialogEntry> {
        self.layers.pop()
    }

    /// Handles Escape against the topmost layer only. Non-dismissible top layers
    /// block Escape so lower layers are never dismissed underneath them.
    pub fn handle_escape(&mut self) -> Option<DialogEntry> {
        if self.layers.last().is_some_and(|entry| entry.dismissible) {
            self.layers.pop()
        } else {
            None
        }
    }

    /// Permits confirmation only when `id` matches the topmost layer.
    #[must_use]
    pub fn handle_confirm(&self, id: Id) -> DialogConfirmOutcome {
        if self.is_top(id) {
            DialogConfirmOutcome::Allowed(id)
        } else {
            DialogConfirmOutcome::Blocked
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enforces_top_only_escape_and_confirm_and_blocks_under_non_dismissible() {
        let base = Id::unique("settings_dialog");
        let confirm = Id::unique("discard_dialog");
        let mut stack = DialogStack::new(2);

        assert_eq!(
            stack.push(DialogEntry {
                id: base,
                restore_focus_to: Some(Id::unique("open_settings")),
                dismissible: true,
            }),
            DialogPushOutcome::Pushed
        );
        assert_eq!(
            stack.push(DialogEntry {
                id: confirm,
                restore_focus_to: Some(Id::unique("discard_btn")),
                dismissible: false,
            }),
            DialogPushOutcome::Pushed
        );

        assert!(!stack.is_top(base) && stack.is_top(confirm));
        assert_eq!(stack.handle_confirm(base), DialogConfirmOutcome::Blocked);
        assert_eq!(
            stack.handle_confirm(confirm),
            DialogConfirmOutcome::Allowed(confirm)
        );
        // Non-dismissible top blocks Escape without closing base dialog underneath.
        assert_eq!(stack.handle_escape(), None);
        assert_eq!(stack.len(), 2);

        let popped = stack.pop();
        assert_eq!(popped.map(|e| e.id), Some(confirm));
        assert_eq!(
            popped.and_then(|e| e.restore_focus_to),
            Some(Id::unique("discard_btn"))
        );

        let esc = stack.handle_escape();
        assert_eq!(esc.map(|e| e.id), Some(base));
        assert!(stack.is_empty());
    }

    #[test]
    fn deduplicates_ids_by_promoting_and_respects_max_depth() {
        let a = Id::unique("a");
        let b = Id::unique("b");
        let c = Id::unique("c");
        let mut zero = DialogStack::new(0);
        assert_eq!(
            zero.push(DialogEntry {
                id: a,
                restore_focus_to: None,
                dismissible: true,
            }),
            DialogPushOutcome::Full
        );

        let mut stack = DialogStack::new(2);
        assert_eq!(
            stack.push(DialogEntry {
                id: a,
                restore_focus_to: None,
                dismissible: true,
            }),
            DialogPushOutcome::Pushed
        );
        assert_eq!(
            stack.push(DialogEntry {
                id: b,
                restore_focus_to: None,
                dismissible: true,
            }),
            DialogPushOutcome::Pushed
        );
        assert_eq!(
            stack.push(DialogEntry {
                id: c,
                restore_focus_to: None,
                dismissible: true,
            }),
            DialogPushOutcome::Full
        );
        // Re-pushing `a` promotes it to top without exceeding max_depth.
        assert_eq!(
            stack.push(DialogEntry {
                id: a,
                restore_focus_to: Some(c),
                dismissible: true,
            }),
            DialogPushOutcome::Promoted
        );
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.top().map(|e| e.id), Some(a));
        assert_eq!(stack.top().and_then(|e| e.restore_focus_to), Some(c));
    }
}
