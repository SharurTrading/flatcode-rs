//! Parallel join barrier that releases only when every branch completes.

use std::collections::HashSet;
use std::hash::Hash;

/// Outcome of reporting a branch completion or failure to a join.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JoinProgress {
    /// The branch was never registered; the join is unchanged.
    UnknownBranch,
    /// The branch had already completed; the join is unchanged.
    AlreadyCompleted,
    /// The branch completed and other branches are still outstanding.
    Waiting {
        /// Number of registered branches not yet completed.
        remaining: usize,
    },
    /// Every registered branch has completed and none failed.
    Ready,
    /// The join is in the failed state, including by this report.
    AlreadyFailed,
}

/// Tracks parallel branches until all complete or one fails.
#[derive(Debug)]
pub struct ParallelJoin<K: Eq + Hash + Clone> {
    branches: HashSet<K>,
    completed: HashSet<K>,
    failed: Option<K>,
}

impl<K: Eq + Hash + Clone> Default for ParallelJoin<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> ParallelJoin<K> {
    /// Creates a join with no registered branches.
    #[must_use]
    pub fn new() -> Self {
        Self {
            branches: HashSet::new(),
            completed: HashSet::new(),
            failed: None,
        }
    }

    /// Registers a branch that must complete before the join is ready.
    ///
    /// # Errors
    /// Returns the branch key unchanged if it is already registered.
    pub fn register(&mut self, branch: K) -> Result<(), K> {
        if self.branches.contains(&branch) {
            return Err(branch);
        }
        self.branches.insert(branch);
        Ok(())
    }

    /// Marks a registered branch complete and reports join progress.
    ///
    /// A failed join reports `AlreadyFailed` for every later completion
    /// and never becomes ready.
    pub fn complete(&mut self, branch: &K) -> JoinProgress {
        if self.failed.is_some() {
            return JoinProgress::AlreadyFailed;
        }
        if !self.branches.contains(branch) {
            return JoinProgress::UnknownBranch;
        }
        if self.completed.contains(branch) {
            return JoinProgress::AlreadyCompleted;
        }
        self.completed.insert(branch.clone());
        if self.completed.len() == self.branches.len() {
            JoinProgress::Ready
        } else {
            JoinProgress::Waiting {
                remaining: self.remaining(),
            }
        }
    }

    /// Marks the join failed through a registered, incomplete branch.
    ///
    /// The first failure stores the failing branch; later failures and
    /// completions leave it unchanged and report `AlreadyFailed`.
    pub fn fail(&mut self, branch: &K) -> JoinProgress {
        if self.failed.is_some() {
            return JoinProgress::AlreadyFailed;
        }
        if !self.branches.contains(branch) {
            return JoinProgress::UnknownBranch;
        }
        if self.completed.contains(branch) {
            return JoinProgress::AlreadyCompleted;
        }
        self.failed = Some(branch.clone());
        JoinProgress::AlreadyFailed
    }

    /// Returns whether every branch completed and none failed.
    ///
    /// A join with no registered branches is never ready.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        !self.branches.is_empty()
            && self.failed.is_none()
            && self.completed.len() == self.branches.len()
    }

    /// Returns the branch that failed the join, if any.
    #[must_use]
    pub fn is_failed(&self) -> Option<&K> {
        self.failed.as_ref()
    }

    /// Returns the number of registered branches not yet completed.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.branches.len().saturating_sub(self.completed.len())
    }

    /// Returns the number of completed branches.
    #[must_use]
    pub fn completed_count(&self) -> usize {
        self.completed.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn join_with(branches: &[&str]) -> ParallelJoin<String> {
        let mut join = ParallelJoin::new();
        for branch in branches {
            join.register((*branch).to_owned())
                .expect("fresh branch registers");
        }
        join
    }

    #[test]
    fn empty_join_is_never_ready() {
        let join: ParallelJoin<String> = ParallelJoin::new();
        assert!(!join.is_ready());
        assert_eq!(join.remaining(), 0);
        assert_eq!(join.completed_count(), 0);
        assert_eq!(join.is_failed(), None);
    }

    #[test]
    fn ready_only_after_every_branch_completes() {
        let mut join = join_with(&["a", "b", "c"]);
        assert_eq!(
            join.complete(&"a".to_owned()),
            JoinProgress::Waiting { remaining: 2 }
        );
        assert!(!join.is_ready());
        assert_eq!(
            join.complete(&"b".to_owned()),
            JoinProgress::Waiting { remaining: 1 }
        );
        assert_eq!(join.complete(&"c".to_owned()), JoinProgress::Ready);
        assert!(join.is_ready());
        assert_eq!(join.completed_count(), 3);
        assert_eq!(join.remaining(), 0);
    }

    #[test]
    fn duplicate_registration_returns_key_and_preserves_state() {
        let mut join = join_with(&["a"]);
        assert_eq!(join.register("a".to_owned()), Err("a".to_owned()));
        assert_eq!(join.remaining(), 1);
        assert_eq!(join.complete(&"a".to_owned()), JoinProgress::Ready);
    }

    #[test]
    fn unknown_and_repeated_completions_change_nothing() {
        let mut join = join_with(&["a", "b"]);
        assert_eq!(
            join.complete(&"missing".to_owned()),
            JoinProgress::UnknownBranch
        );
        assert_eq!(join.completed_count(), 0);
        assert_eq!(
            join.complete(&"a".to_owned()),
            JoinProgress::Waiting { remaining: 1 }
        );
        assert_eq!(
            join.complete(&"a".to_owned()),
            JoinProgress::AlreadyCompleted
        );
        assert_eq!(join.completed_count(), 1);
        assert_eq!(join.remaining(), 1);
        assert!(!join.is_ready());
    }

    #[test]
    fn first_failure_blocks_readiness_permanently() {
        let mut join = join_with(&["a", "b"]);
        assert_eq!(join.fail(&"a".to_owned()), JoinProgress::AlreadyFailed);
        assert_eq!(join.is_failed().map(String::as_str), Some("a"));
        assert_eq!(join.complete(&"b".to_owned()), JoinProgress::AlreadyFailed);
        assert_eq!(join.fail(&"b".to_owned()), JoinProgress::AlreadyFailed);
        assert_eq!(join.is_failed().map(String::as_str), Some("a"));
        assert!(!join.is_ready());
        assert_eq!(join.completed_count(), 0);
    }

    #[test]
    fn failing_unknown_or_completed_branch_does_not_fail_join() {
        let mut join = join_with(&["a", "b"]);
        assert_eq!(
            join.fail(&"missing".to_owned()),
            JoinProgress::UnknownBranch
        );
        assert_eq!(join.is_failed(), None);
        assert_eq!(
            join.complete(&"a".to_owned()),
            JoinProgress::Waiting { remaining: 1 }
        );
        assert_eq!(join.fail(&"a".to_owned()), JoinProgress::AlreadyCompleted);
        assert_eq!(join.is_failed(), None);
        assert_eq!(join.complete(&"b".to_owned()), JoinProgress::Ready);
        assert!(join.is_ready());
    }
}
