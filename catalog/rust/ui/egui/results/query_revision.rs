//! Query results tied to the most recent requested revision.
/// Latest query revision and accepted result.
#[derive(Debug)]
pub struct QueryRevision<T> {
    requested: Option<u64>,
    result: Option<T>,
}
impl<T> Default for QueryRevision<T> {
    fn default() -> Self {
        Self {
            requested: None,
            result: None,
        }
    }
}
impl<T> QueryRevision<T> {
    /// Starts a strictly newer revision and clears prior result.
    pub fn start(&mut self, revision: u64) -> bool {
        if self.requested.is_some_and(|old| revision <= old) {
            return false;
        }
        self.requested = Some(revision);
        self.result = None;
        true
    }
    /// Accepts only a first completion for the current requested revision.
    ///
    /// # Errors
    /// Returns the supplied value intact for stale, unknown or duplicate completion.
    pub fn complete(&mut self, revision: u64, result: T) -> Result<(), T> {
        if self.requested != Some(revision) || self.result.is_some() {
            return Err(result);
        }
        self.result = Some(result);
        Ok(())
    }
    /// Borrows the result of the current query when complete.
    #[must_use]
    pub const fn current(&self) -> Option<&T> {
        self.result.as_ref()
    }
    /// Whether the current request awaits a completion.
    #[must_use]
    pub const fn pending(&self) -> bool {
        self.requested.is_some() && self.result.is_none()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_and_duplicate_responses_cannot_replace_current_result() {
        let mut query = QueryRevision::default();
        assert!(query.start(1));
        assert!(query.start(2));
        assert_eq!(query.complete(1, "old"), Err("old"));
        assert!(query.pending());
        assert_eq!(query.complete(2, "new"), Ok(()));
        assert_eq!(query.complete(2, "other"), Err("other"));
        assert_eq!(query.current(), Some(&"new"));
        assert!(!query.start(1));
        assert!(!query.pending());
    }
}
