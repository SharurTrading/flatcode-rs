//! Completed command outcomes retained for exact replay.
use std::collections::BTreeMap;
use std::num::NonZeroUsize;

/// Lookup result for a command identity.
#[derive(Debug, PartialEq, Eq)]
pub enum ReplayResult<'a, R> {
    /// No completed command is retained for the identity.
    Missing,
    /// Same command completed, return recorded result.
    Completed(&'a R),
    /// Identity already represents a different request.
    Conflict,
}

/// Bounded, explicitly retired completed command outcomes.
#[derive(Debug)]
pub struct CommandResultReplay<K, Q, R> {
    capacity: NonZeroUsize,
    completed: BTreeMap<K, (Q, R)>,
}
impl<K: Ord, Q: Eq, R> CommandResultReplay<K, Q, R> {
    /// Creates an empty outcome table.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            completed: BTreeMap::new(),
        }
    }
    /// Checks a retry against its original request.
    #[must_use]
    pub fn lookup(&self, key: &K, request: &Q) -> ReplayResult<'_, R> {
        match self.completed.get(key) {
            None => ReplayResult::Missing,
            Some((previous, result)) if previous == request => ReplayResult::Completed(result),
            Some(_) => ReplayResult::Conflict,
        }
    }
    /// Records a terminal command outcome without replacing retained history.
    /// # Errors
    /// Returns all inputs when full or identity already recorded.
    pub fn record(&mut self, key: K, request: Q, result: R) -> Result<(), (K, Q, R)> {
        if self.completed.len() == self.capacity.get() || self.completed.contains_key(&key) {
            return Err((key, request, result));
        }
        self.completed.insert(key, (request, result));
        Ok(())
    }
    /// Retires an identity after retries are no longer permitted.
    pub fn forget(&mut self, key: &K) -> Option<R> {
        self.completed.remove(key).map(|(_, result)| result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_retry_replays_result_and_changed_request_conflicts() {
        let mut replay = CommandResultReplay::new(NonZeroUsize::MIN);
        assert_eq!(replay.lookup(&1, &"create"), ReplayResult::Missing);
        assert_eq!(replay.record(1, "create", 42), Ok(()));
        assert_eq!(replay.lookup(&1, &"create"), ReplayResult::Completed(&42));
        assert_eq!(replay.lookup(&1, &"delete"), ReplayResult::Conflict);
    }
    #[test]
    fn full_table_never_evicts_existing_result() {
        let mut replay = CommandResultReplay::new(NonZeroUsize::MIN);
        assert_eq!(replay.record(1, "create", 42), Ok(()));
        assert_eq!(replay.record(2, "create", 43), Err((2, "create", 43)));
        assert_eq!(replay.lookup(&1, &"create"), ReplayResult::Completed(&42));
        assert_eq!(replay.forget(&1), Some(42));
        assert_eq!(replay.record(2, "create", 43), Ok(()));
    }
    #[test]
    fn duplicate_record_cannot_replace_prior_result() {
        let mut replay = CommandResultReplay::new(NonZeroUsize::new(2).expect("positive"));
        assert_eq!(replay.record(1, "a", 1), Ok(()));
        assert_eq!(replay.record(1, "a", 2), Err((1, "a", 2)));
        assert_eq!(replay.lookup(&1, &"a"), ReplayResult::Completed(&1));
        assert_eq!(replay.forget(&2), None);
    }
}
