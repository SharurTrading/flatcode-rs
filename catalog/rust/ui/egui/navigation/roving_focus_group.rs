//! Pure roving focus navigation helper skipping disabled items without modulo.

/// Direction or boundary command for [`RovingFocusGroup`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RovingMove {
    /// Advance to the next enabled item, wrapping to the first.
    Next,
    /// Move to the previous enabled item, wrapping to the last.
    Previous,
    /// Jump to the first enabled item.
    First,
    /// Jump to the last enabled item.
    Last,
}

/// Tracks the single active tab stop across an ordered list of items whose
/// enabled state may change between frames.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RovingFocusGroup {
    active: Option<usize>,
}

impl RovingFocusGroup {
    /// Creates a roving focus group with no active item yet.
    #[must_use]
    pub const fn new() -> Self {
        Self { active: None }
    }

    /// Returns the stored active index without revalidating against `enabled`.
    #[must_use]
    pub const fn active(self) -> Option<usize> {
        self.active
    }

    /// Ensures the active index points to an enabled entry, falling back to the
    /// first enabled index or `None` when the group is empty or fully disabled.
    pub fn reconcile(&mut self, enabled: &[bool]) -> Option<usize> {
        if let Some(idx) = self.active
            && enabled.get(idx).copied() == Some(true)
        {
            return Some(idx);
        }
        self.active = first_enabled(enabled);
        self.active
    }

    /// Explicitly sets the active index if it is in bounds and enabled;
    /// otherwise reconciles to the first enabled index.
    pub fn set_active(&mut self, index: Option<usize>, enabled: &[bool]) -> Option<usize> {
        self.active = index;
        self.reconcile(enabled)
    }

    /// Returns whether `index` is currently the single roving tab stop.
    #[must_use]
    pub fn is_tab_stop(self, index: usize, enabled: &[bool]) -> bool {
        let mut copy = self;
        copy.reconcile(enabled) == Some(index)
    }

    /// Applies `movement` over `enabled`, wrapping around boundaries while
    /// skipping disabled entries and avoiding runtime `%` operations.
    pub fn step(&mut self, enabled: &[bool], movement: RovingMove) -> Option<usize> {
        let len = enabled.len();
        if len == 0 {
            self.active = None;
            return None;
        }
        let next = match movement {
            RovingMove::First => first_enabled(enabled),
            RovingMove::Last => last_enabled(enabled),
            RovingMove::Next => {
                let current = self.reconcile(enabled)?;
                search_wrap(enabled, current, true)
            }
            RovingMove::Previous => {
                let current = self.reconcile(enabled)?;
                search_wrap(enabled, current, false)
            }
        };
        self.active = next;
        next
    }
}

fn first_enabled(enabled: &[bool]) -> Option<usize> {
    enabled.iter().position(|flag| *flag)
}

fn last_enabled(enabled: &[bool]) -> Option<usize> {
    enabled.iter().rposition(|flag| *flag)
}

fn search_wrap(enabled: &[bool], start: usize, forward: bool) -> Option<usize> {
    let len = enabled.len();
    if len == 0 {
        return None;
    }
    let last_idx = len.saturating_sub(1);
    let mut idx = start;
    for _ in 0..len {
        idx = if forward {
            let candidate = idx.saturating_add(1);
            if candidate >= len { 0 } else { candidate }
        } else if idx == 0 {
            last_idx
        } else {
            idx.saturating_sub(1)
        };
        if enabled.get(idx).copied() == Some(true) {
            return Some(idx);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_all_disabled_groups_return_none() {
        let mut group = RovingFocusGroup::new();
        assert_eq!(group.step(&[], RovingMove::Next), None);
        assert_eq!(group.reconcile(&[false, false]), None);
        assert_eq!(group.step(&[false, false], RovingMove::Last), None);
        assert!(!group.is_tab_stop(0, &[false]));
    }

    #[test]
    fn wraps_forward_and_backward_skipping_disabled_items() {
        let enabled = [false, true, false, true, true, false];
        let mut group = RovingFocusGroup::new();

        assert_eq!(group.reconcile(&enabled), Some(1));
        assert!(group.is_tab_stop(1, &enabled));
        assert!(!group.is_tab_stop(3, &enabled));

        assert_eq!(group.step(&enabled, RovingMove::Next), Some(3));
        assert_eq!(group.step(&enabled, RovingMove::Next), Some(4));
        assert_eq!(group.step(&enabled, RovingMove::Next), Some(1));
        assert_eq!(group.step(&enabled, RovingMove::Previous), Some(4));
        assert_eq!(group.step(&enabled, RovingMove::First), Some(1));
        assert_eq!(group.step(&enabled, RovingMove::Last), Some(4));
    }

    #[test]
    fn reconciles_when_active_item_becomes_disabled_or_removed() {
        let mut group = RovingFocusGroup::new();
        assert_eq!(group.set_active(Some(2), &[true, true, true]), Some(2));
        assert_eq!(group.reconcile(&[true, true, false]), Some(0));
        assert_eq!(group.active(), Some(0));
        assert_eq!(group.set_active(Some(5), &[false, true]), Some(1));
        // Single enabled item wraps back to itself.
        assert_eq!(group.step(&[false, true], RovingMove::Next), Some(1));
        assert_eq!(group.step(&[false, true], RovingMove::Previous), Some(1));
    }
}
