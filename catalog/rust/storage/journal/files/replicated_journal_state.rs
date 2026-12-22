//! Payload-free replicated log view with a follower catch-up plan.

/// One replicated log entry, reduced to the fields replicas compare.
///
/// Payloads live with the caller; agreement between replicas is decided
/// by the term that created the entry and a hash of its content.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct LogEntry {
    /// Leader term that created the entry.
    pub term: u64,
    /// Caller hash of the entry's payload.
    pub hash: u64,
}

/// How a follower log must change to match a leader log.
///
/// Indexes are 1-based log positions. Applying the plan truncates the
/// follower to `truncate_to` entries and then copies the leader's
/// entries from `append_from` onward, so a plan is only valid for the
/// exact leader log it was computed against.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CatchupPlan {
    /// Entry count (and last index) the follower keeps: the length of
    /// the longest prefix on which both logs agree.
    pub truncate_to: u64,
    /// First leader index to copy; `truncate_to + 1`. When this is past
    /// the leader's last index the plan is a pure truncation.
    pub append_from: u64,
    /// Whether the two logs are already identical.
    pub up_to_date: bool,
}

/// One replica's view of a replicated log, without payloads.
///
/// Entries are addressed by 1-based index: the first appended entry is
/// index 1. Two views agree on a prefix when term and hash match at
/// every index in it, which is what [`ReplicatedLogState::plan_catchup`]
/// measures — the standard first step of bringing a follower (or a
/// rejoining ex-leader with uncommitted extra entries) back in line.
///
/// ```
/// use app_components::replicated_journal_state::ReplicatedLogState;
/// let mut leader = ReplicatedLogState::new();
/// leader.append_local(1, 100);
/// leader.append_local(2, 200);
/// let mut follower = ReplicatedLogState::new();
/// follower.append_local(1, 100);
/// follower.append_local(1, 999);
/// let plan = follower.plan_catchup(&leader);
/// assert_eq!(plan.truncate_to, 1);
/// follower.apply_catchup(&leader, plan);
/// assert!(follower.is_up_to_date(&leader));
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ReplicatedLogState {
    entries: Vec<LogEntry>,
}

impl ReplicatedLogState {
    /// Create an empty log view.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Append an entry at the next index (`last_index() + 1`).
    pub fn append_local(&mut self, term: u64, hash: u64) {
        self.entries.push(LogEntry { term, hash });
    }

    /// Return the index of the last entry, or zero when empty.
    #[must_use]
    pub fn last_index(&self) -> u64 {
        u64::try_from(self.entries.len()).unwrap_or(u64::MAX)
    }

    /// Return the entry at 1-based `index`, if it exists.
    #[must_use]
    pub fn entry(&self, index: u64) -> Option<LogEntry> {
        let offset = usize::try_from(index.checked_sub(1)?).ok()?;
        self.entries.get(offset).copied()
    }

    /// Return the number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Return whether the log has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Plan how this log catches up to `leader`.
    ///
    /// The longest common prefix — indexes where term and hash are
    /// equal in both logs — is kept; everything past it in this log is
    /// conflicting or extra and is truncated, then the leader's
    /// remaining entries are copied. A leader shorter than this log
    /// therefore yields a plan that only truncates.
    #[must_use]
    pub fn plan_catchup(&self, leader: &Self) -> CatchupPlan {
        let common = self
            .entries
            .iter()
            .zip(&leader.entries)
            .take_while(|(mine, theirs)| mine == theirs)
            .count();
        let truncate_to = u64::try_from(common).unwrap_or(u64::MAX);
        CatchupPlan {
            truncate_to,
            append_from: truncate_to.saturating_add(1),
            up_to_date: common == self.entries.len() && common == leader.entries.len(),
        }
    }

    /// Truncate to the plan's common prefix and copy the leader's tail.
    ///
    /// `plan` must come from [`ReplicatedLogState::plan_catchup`]
    /// against this same `leader`; a stale plan is clamped rather
    /// than followed past either log's end, but only a fresh plan
    /// guarantees the logs match afterwards.
    pub fn apply_catchup(&mut self, leader: &Self, plan: CatchupPlan) {
        let keep = usize::try_from(plan.truncate_to)
            .unwrap_or(usize::MAX)
            .min(self.entries.len());
        self.entries.truncate(keep);
        let start = usize::try_from(plan.append_from.saturating_sub(1)).unwrap_or(usize::MAX);
        if let Some(tail) = leader.entries.get(start..) {
            self.entries.extend_from_slice(tail);
        }
    }

    /// Return whether this log is identical to `leader`.
    #[must_use]
    pub fn is_up_to_date(&self, leader: &Self) -> bool {
        self.entries == leader.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_one_based_and_append_at_the_next_index() {
        let mut state = ReplicatedLogState::new();
        assert!(state.is_empty());
        assert_eq!(state.last_index(), 0);
        assert_eq!(state.entry(1), None);
        state.append_local(3, 30);
        state.append_local(3, 31);
        assert_eq!(state.len(), 2);
        assert_eq!(state.last_index(), 2);
        assert_eq!(state.entry(0), None);
        assert_eq!(state.entry(1), Some(LogEntry { term: 3, hash: 30 }));
        assert_eq!(state.entry(2), Some(LogEntry { term: 3, hash: 31 }));
        assert_eq!(state.entry(3), None);
    }

    #[test]
    fn identical_logs_are_up_to_date_with_a_no_op_plan() {
        let leader = log(&[(1, 10), (2, 20)]);
        let follower = log(&[(1, 10), (2, 20)]);
        let plan = follower.plan_catchup(&leader);
        assert_eq!(
            plan,
            CatchupPlan {
                truncate_to: 2,
                append_from: 3,
                up_to_date: true
            }
        );
        assert!(follower.is_up_to_date(&leader));
    }

    #[test]
    fn follower_behind_appends_the_leader_tail() {
        let leader = log(&[(1, 10), (1, 11), (2, 20)]);
        let mut follower = log(&[(1, 10)]);
        let plan = follower.plan_catchup(&leader);
        assert_eq!(plan.truncate_to, 1);
        assert_eq!(plan.append_from, 2);
        assert!(!plan.up_to_date);
        follower.apply_catchup(&leader, plan);
        assert!(follower.is_up_to_date(&leader));
        assert_eq!(follower.last_index(), 3);
    }

    #[test]
    fn diverged_suffix_is_truncated_at_the_first_mismatch() {
        let leader = log(&[(1, 10), (2, 20), (2, 21)]);
        // Same hash but a different term at index 2 still diverges.
        let mut follower = log(&[(1, 10), (1, 20), (1, 99)]);
        let plan = follower.plan_catchup(&leader);
        assert_eq!(plan.truncate_to, 1);
        assert_eq!(plan.append_from, 2);
        follower.apply_catchup(&leader, plan);
        assert!(follower.is_up_to_date(&leader));
    }

    #[test]
    fn empty_follower_copies_the_whole_leader_log() {
        let leader = log(&[(1, 10), (1, 11)]);
        let mut follower = ReplicatedLogState::new();
        let plan = follower.plan_catchup(&leader);
        assert_eq!(
            plan,
            CatchupPlan {
                truncate_to: 0,
                append_from: 1,
                up_to_date: false
            }
        );
        follower.apply_catchup(&leader, plan);
        assert!(follower.is_up_to_date(&leader));
    }

    #[test]
    fn shorter_leader_truncates_the_followers_extra_entries() {
        let leader = log(&[(1, 10)]);
        let mut follower = log(&[(1, 10), (1, 11), (1, 12)]);
        let plan = follower.plan_catchup(&leader);
        assert_eq!(plan.truncate_to, 1);
        assert_eq!(plan.append_from, 2);
        assert!(!plan.up_to_date);
        follower.apply_catchup(&leader, plan);
        assert_eq!(follower, leader);
    }

    #[test]
    fn disjoint_first_entries_truncate_everything() {
        let leader = log(&[(2, 20)]);
        let mut follower = log(&[(1, 10), (1, 11)]);
        let plan = follower.plan_catchup(&leader);
        assert_eq!(plan.truncate_to, 0);
        follower.apply_catchup(&leader, plan);
        assert!(follower.is_up_to_date(&leader));
        assert_eq!(ReplicatedLogState::default(), ReplicatedLogState::new());
    }

    fn log(entries: &[(u64, u64)]) -> ReplicatedLogState {
        let mut state = ReplicatedLogState::new();
        for &(term, hash) in entries {
            state.append_local(term, hash);
        }
        state
    }
}
