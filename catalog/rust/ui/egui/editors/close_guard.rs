//! Explicit close resolution for a document with unsaved edits.
/// Host decision after asking about unsaved edits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseChoice {
    /// Keep the document open.
    Cancel,
    /// Discard the document draft.
    Discard,
    /// Save the document, then request close again when clean.
    Save,
}
/// Result of a close request or its resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseRequest {
    /// Close this document.
    Close(u64),
    /// Ask the user about this dirty document.
    Confirm(u64),
    /// Start a save for this document.
    Save(u64),
    /// A decision is already pending or a request was cancelled.
    None,
}
/// One pending dirty-close confirmation.
#[derive(Default, Debug)]
pub struct CloseGuard {
    pending: Option<u64>,
}
impl CloseGuard {
    /// Returns the pending document identity.
    #[must_use]
    pub const fn pending(&self) -> Option<u64> {
        self.pending
    }
    /// Allows clean closure immediately or holds one dirty closure for confirmation.
    pub fn request(&mut self, document: u64, dirty: bool) -> CloseRequest {
        if self.pending.is_some() {
            return CloseRequest::None;
        }
        if dirty {
            self.pending = Some(document);
            CloseRequest::Confirm(document)
        } else {
            CloseRequest::Close(document)
        }
    }
    /// Resolves only the current pending document.
    pub fn resolve(&mut self, document: u64, choice: CloseChoice) -> CloseRequest {
        if self.pending != Some(document) {
            return CloseRequest::None;
        }
        self.pending = None;
        match choice {
            CloseChoice::Cancel => CloseRequest::None,
            CloseChoice::Discard => CloseRequest::Close(document),
            CloseChoice::Save => CloseRequest::Save(document),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn conflicting_requests_do_not_replace_pending_close_identity() {
        let mut guard = CloseGuard::default();
        assert_eq!(guard.request(1, true), CloseRequest::Confirm(1));
        assert_eq!(guard.request(2, false), CloseRequest::None);
        assert_eq!(guard.resolve(2, CloseChoice::Discard), CloseRequest::None);
        assert_eq!(guard.resolve(1, CloseChoice::Save), CloseRequest::Save(1));
        assert_eq!(guard.request(1, false), CloseRequest::Close(1));
    }
    #[test]
    fn cancellation_keeps_dirty_document_open_and_clears_pending() {
        let mut guard = CloseGuard::default();
        guard.request(1, true);
        assert_eq!(guard.resolve(1, CloseChoice::Cancel), CloseRequest::None);
        assert_eq!(guard.pending(), None);
    }
}
