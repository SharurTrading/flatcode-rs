//! Draft identity independent of the most recently acknowledged save.

/// Editable value and the last successfully saved value.
#[derive(Debug)]
pub struct DraftResolution<T> {
    saved: T,
    draft: T,
}

impl<T: Clone + PartialEq> DraftResolution<T> {
    /// Starts with a saved value and its editable copy.
    pub fn new(saved: T) -> Self {
        Self {
            draft: saved.clone(),
            saved,
        }
    }

    /// Borrows the draft.
    #[must_use]
    pub const fn draft(&self) -> &T {
        &self.draft
    }

    /// Mutably borrows the independent editable value.
    pub const fn edit(&mut self) -> &mut T {
        &mut self.draft
    }

    /// Creates the exact snapshot for a save operation.
    #[must_use]
    pub fn sent(&self) -> T {
        self.draft.clone()
    }

    /// Acknowledges the exact snapshot successfully saved.
    pub fn saved(&mut self, snapshot: T) {
        self.saved = snapshot;
    }

    /// Restores the last acknowledged value.
    pub fn discard(&mut self) {
        self.draft = self.saved.clone();
    }

    /// Whether the editable value differs from the last acknowledged snapshot.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        self.draft != self.saved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edits_during_save_remain_dirty_after_acknowledgement() {
        let mut session = DraftResolution::new(String::from("draft"));
        session.edit().push('1');
        let submitted = session.sent();
        session.edit().push('2');
        session.saved(submitted);
        assert!(session.is_dirty());
        session.discard();
        assert_eq!(session.draft(), "draft1");
        assert!(!session.is_dirty());
    }
    #[test]
    fn acknowledging_current_draft_clears_dirty_state() {
        let mut session = DraftResolution::new(0);
        *session.edit() = 1;
        session.saved(session.sent());
        assert!(!session.is_dirty());
    }
}
