//! Anchored transient popover lifecycle state with focus restoration tracking.

use eframe::egui::Id;

/// Reason a popover closed, governing whether focus returns to the trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PopoverDismissReason {
    /// Host or action explicitly closed the popover.
    ExplicitClose,
    /// User toggled the trigger button closed.
    Toggle,
    /// User pressed Escape to dismiss the popover.
    Escape,
    /// User clicked outside; do not steal focus from the new target.
    OutsideClick,
}

/// Lifecycle state for one anchored transient popover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PopoverState {
    open: bool,
    anchor_id: Option<Id>,
    restore_focus_to: Option<Id>,
}

impl PopoverState {
    /// Creates a closed popover state.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            open: false,
            anchor_id: None,
            restore_focus_to: None,
        }
    }

    /// Whether the popover is currently open.
    #[must_use]
    pub const fn is_open(self) -> bool {
        self.open
    }

    /// Active anchor widget identifier while open.
    #[must_use]
    pub const fn anchor_id(self) -> Option<Id> {
        if self.open { self.anchor_id } else { None }
    }

    /// Focus target saved for restoring when dismissed via keyboard or explicit close.
    #[must_use]
    pub const fn restore_focus_target(self) -> Option<Id> {
        if self.open {
            self.restore_focus_to
        } else {
            None
        }
    }

    /// Opens (or re-anchors) the popover with an optional focus restoration target.
    pub const fn open(&mut self, anchor_id: Id, restore_focus_to: Option<Id>) {
        self.open = true;
        self.anchor_id = Some(anchor_id);
        self.restore_focus_to = restore_focus_to;
    }

    /// Closes the popover and returns the widget ID that should regain focus, if any.
    ///
    /// Dismissals from [`PopoverDismissReason::OutsideClick`] return `None` so
    /// focus stays on whatever element the user clicked.
    pub const fn close(&mut self, reason: PopoverDismissReason) -> Option<Id> {
        if !self.open {
            return None;
        }
        let target = self.restore_focus_to;
        self.open = false;
        self.anchor_id = None;
        self.restore_focus_to = None;
        match reason {
            PopoverDismissReason::OutsideClick => None,
            PopoverDismissReason::ExplicitClose
            | PopoverDismissReason::Toggle
            | PopoverDismissReason::Escape => target,
        }
    }

    /// Toggles the popover for `anchor_id`. Switching from a different anchor keeps
    /// the popover open and re-anchors it. Returns `(is_open, focus_restore_target)`.
    pub fn toggle(&mut self, anchor_id: Id, restore_focus_to: Option<Id>) -> (bool, Option<Id>) {
        if self.open && self.anchor_id == Some(anchor_id) {
            let restore = self.close(PopoverDismissReason::Toggle);
            (false, restore)
        } else {
            self.open(anchor_id, restore_focus_to);
            (true, None)
        }
    }

    /// Dismisses an open popover on Escape and returns its focus restoration target.
    pub const fn handle_escape(&mut self) -> Option<Id> {
        self.close(PopoverDismissReason::Escape)
    }

    /// Dismisses an open popover on outside click without stealing focus.
    /// Returns `true` if the popover transitioned from open to closed.
    pub const fn handle_outside_click(&mut self) -> bool {
        if !self.open {
            return false;
        }
        let _ = self.close(PopoverDismissReason::OutsideClick);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_and_toggle_restore_focus_while_outside_click_preserves_target() {
        let anchor = Id::unique("filter_btn");
        let other = Id::unique("sort_btn");
        let mut state = PopoverState::new();
        assert!(!state.is_open());
        assert_eq!(state.handle_escape(), None);
        assert!(!state.handle_outside_click());

        let (open, restore) = state.toggle(anchor, Some(anchor));
        assert!(open && restore.is_none());
        assert_eq!(state.anchor_id(), Some(anchor));
        assert_eq!(state.restore_focus_target(), Some(anchor));

        // Escape dismisses and yields the restore target.
        assert_eq!(state.handle_escape(), Some(anchor));
        assert!(!state.is_open());

        // Switching anchor while open re-anchors instead of closing.
        state.open(anchor, Some(anchor));
        let (still_open, _) = state.toggle(other, Some(other));
        assert!(still_open && state.anchor_id() == Some(other));

        // Outside click closes without returning a focus target.
        assert!(state.handle_outside_click());
        assert!(!state.is_open());
        assert_eq!(state.anchor_id(), None);
    }

    #[test]
    fn explicit_close_returns_restore_target_once() {
        let trigger = Id::unique("menu_trigger");
        let mut state = PopoverState::new();
        state.open(trigger, Some(trigger));
        assert_eq!(
            state.close(PopoverDismissReason::ExplicitClose),
            Some(trigger)
        );
        assert_eq!(state.close(PopoverDismissReason::ExplicitClose), None);
    }
}
