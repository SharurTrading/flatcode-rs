//! Track committed offsets for members of a consumer group.

use std::collections::HashMap;
use std::hash::Hash;

/// Committed offsets keyed by consumer-group member.
///
/// The group offset is the minimum committed offset, so it advances only
/// as fast as the slowest member.
#[derive(Debug)]
pub struct ConsumerGroup<K> {
    members: HashMap<K, u64>,
}

impl<K: Eq + Hash + Clone> ConsumerGroup<K> {
    /// Create an empty consumer group.
    #[must_use]
    pub fn new() -> Self {
        Self {
            members: HashMap::new(),
        }
    }

    /// Add `member` at `committed_offset`.
    ///
    /// Rejoining replaces the stored offset and returns the previous one;
    /// a first join returns `None`.
    pub fn join(&mut self, member: K, committed_offset: u64) -> Option<u64> {
        self.members.insert(member, committed_offset)
    }

    /// Advance `member`'s committed offset.
    ///
    /// Returns `false` for an unknown member. For a known member the
    /// offset only moves forward: a lower offset is ignored and the call
    /// still returns `true`, because the member exists.
    pub fn commit(&mut self, member: &K, offset: u64) -> bool {
        let Some(committed) = self.members.get_mut(member) else {
            return false;
        };
        if offset > *committed {
            *committed = offset;
        }
        true
    }

    /// Remove `member`, returning its committed offset if present.
    pub fn leave(&mut self, member: &K) -> Option<u64> {
        self.members.remove(member)
    }

    /// Return the member's committed offset, if it is in the group.
    #[must_use]
    pub fn committed_offset(&self, member: &K) -> Option<u64> {
        self.members.get(member).copied()
    }

    /// Return the minimum committed offset, or `None` when empty.
    #[must_use]
    pub fn group_offset(&self) -> Option<u64> {
        self.members.values().copied().min()
    }

    /// Return how far `member` is behind `head_offset`.
    ///
    /// The distance saturates at zero when the member is at or past the
    /// head. Returns `None` for an unknown member.
    #[must_use]
    pub fn lag(&self, member: &K, head_offset: u64) -> Option<u64> {
        self.members
            .get(member)
            .map(|committed| head_offset.saturating_sub(*committed))
    }

    /// Return members whose lag behind `head_offset` exceeds `max_lag`.
    ///
    /// Member order is unspecified.
    #[must_use]
    pub fn lagging_members(&self, head_offset: u64, max_lag: u64) -> Vec<K> {
        self.members
            .iter()
            .filter(|(_, committed)| head_offset.saturating_sub(**committed) > max_lag)
            .map(|(member, _)| member.clone())
            .collect()
    }

    /// Return the number of members in the group.
    #[must_use]
    pub fn len(&self) -> usize {
        self.members.len()
    }

    /// Return whether the group has no members.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.members.is_empty()
    }
}

impl<K: Eq + Hash + Clone> Default for ConsumerGroup<K> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_group_has_no_offset_and_no_lagging_members() {
        let group = ConsumerGroup::<&str>::new();
        assert!(group.is_empty());
        assert_eq!(group.len(), 0);
        assert_eq!(group.group_offset(), None);
        assert_eq!(group.lag(&"a", 10), None);
        assert_eq!(group.lagging_members(10, 0), Vec::<&str>::new());
    }

    #[test]
    fn join_returns_none_first_and_previous_offset_on_rejoin() {
        let mut group = ConsumerGroup::new();
        assert_eq!(group.join("a", 5), None);
        assert_eq!(group.join("b", 9), None);
        assert_eq!(group.join("a", 7), Some(5));
        assert_eq!(group.committed_offset(&"a"), Some(7));
        assert_eq!(group.len(), 2);
    }

    #[test]
    fn commit_advances_monotonically_and_ignores_lower_offsets() {
        let mut group = ConsumerGroup::new();
        group.join("a", 5);
        assert!(group.commit(&"a", 8));
        assert_eq!(group.committed_offset(&"a"), Some(8));
        assert!(group.commit(&"a", 3));
        assert_eq!(group.committed_offset(&"a"), Some(8));
        assert!(group.commit(&"a", 8));
        assert_eq!(group.committed_offset(&"a"), Some(8));
    }

    #[test]
    fn commit_and_leave_for_unknown_member_report_absence() {
        let mut group = ConsumerGroup::new();
        assert!(!group.commit(&"ghost", 1));
        assert_eq!(group.leave(&"ghost"), None);
        group.join("a", 4);
        assert_eq!(group.leave(&"a"), Some(4));
        assert_eq!(group.leave(&"a"), None);
        assert!(group.is_empty());
    }

    #[test]
    fn group_offset_is_minimum_and_rises_when_slowest_leaves() {
        let mut group = ConsumerGroup::new();
        group.join("a", 10);
        group.join("b", 4);
        group.join("c", 7);
        assert_eq!(group.group_offset(), Some(4));
        assert!(group.commit(&"b", 12));
        assert_eq!(group.group_offset(), Some(7));
        assert_eq!(group.leave(&"c"), Some(7));
        assert_eq!(group.group_offset(), Some(10));
    }

    #[test]
    fn lag_saturates_at_zero_past_head() {
        let mut group = ConsumerGroup::new();
        group.join("a", 6);
        group.join("b", 15);
        assert_eq!(group.lag(&"a", 10), Some(4));
        assert_eq!(group.lag(&"b", 10), Some(0));
        assert_eq!(group.lag(&"a", 6), Some(0));
        assert_eq!(group.lag(&"ghost", 10), None);
    }

    #[test]
    fn lagging_members_reports_only_members_past_threshold() {
        let mut group = ConsumerGroup::new();
        group.join("slow", 1);
        group.join("mid", 8);
        group.join("fast", 10);
        let mut lagging = group.lagging_members(10, 2);
        lagging.sort_unstable();
        assert_eq!(lagging, ["slow"]);
        let mut lagging = group.lagging_members(10, 1);
        lagging.sort_unstable();
        assert_eq!(lagging, ["mid", "slow"]);
        assert_eq!(group.lagging_members(10, 9), Vec::<&str>::new());
    }
}
