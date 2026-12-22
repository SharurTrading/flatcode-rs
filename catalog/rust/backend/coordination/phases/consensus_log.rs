//! A replicated log view with majority-commit tracking over registered nodes.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::Hash;

/// Why a new leader term could not begin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsensusLogError {
    /// The term does not exceed the current term.
    StaleTerm,
    /// The named leader is not a registered node.
    UnknownNode,
}

impl fmt::Display for ConsensusLogError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::StaleTerm => formatter.write_str("term does not exceed the current term"),
            Self::UnknownNode => formatter.write_str("leader is not a registered node"),
        }
    }
}

impl std::error::Error for ConsensusLogError {}

/// One replica's view of a consensus log and its commit progress.
///
/// Entries are numbered from 1 and stamped with the term in which they
/// were appended. This component models a single log: appending is
/// always allowed and stamps the current term, so callers that accept
/// entries only from a leader must check leadership before appending.
/// Each registered node has a match index — the highest entry it has
/// acknowledged — and the commit index is the highest entry a strict
/// majority has acknowledged. The recorded leader acknowledges its own
/// appends when it is registered. [`ConsensusLog::truncate_after`]
/// repairs a follower log by dropping a divergent suffix.
///
/// ```
/// use app_components::consensus_log::ConsensusLog;
/// let mut log: ConsensusLog<&str, &str> = ConsensusLog::new();
/// log.register_node("a")?;
/// log.register_node("b")?;
/// log.register_node("c")?;
/// log.begin_term(1, "a")?;
/// let index = log.append("set x=1");
/// assert_eq!(index, 1);
/// assert_eq!(log.commit_index(), 0);
/// assert!(log.record_ack(&"b", 1));
/// assert_eq!(log.commit_index(), 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct ConsensusLog<N: Eq + Hash + Clone, E> {
    nodes: HashSet<N>,
    leader: Option<N>,
    term: u64,
    entries: Vec<(u64, E)>,
    match_indexes: HashMap<N, u64>,
}

impl<N: Eq + Hash + Clone, E> Default for ConsensusLog<N, E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<N: Eq + Hash + Clone, E> ConsensusLog<N, E> {
    /// Creates an empty log at term 0 with no registered nodes.
    #[must_use]
    pub fn new() -> Self {
        Self {
            nodes: HashSet::new(),
            leader: None,
            term: 0,
            entries: Vec::new(),
            match_indexes: HashMap::new(),
        }
    }

    /// Registers one node, returning it back when already registered.
    ///
    /// # Errors
    /// Returns the node unchanged when it is already registered.
    pub fn register_node(&mut self, node: N) -> Result<(), N> {
        if self.nodes.contains(&node) {
            return Err(node);
        }
        self.nodes.insert(node);
        Ok(())
    }

    /// Begins `term` under `leader`; entries and match indexes are kept.
    ///
    /// # Errors
    /// Returns [`ConsensusLogError::StaleTerm`] when `term` does not
    /// exceed the current term, or [`ConsensusLogError::UnknownNode`]
    /// when the leader is not registered; nothing changes either way.
    pub fn begin_term(&mut self, term: u64, leader: N) -> Result<(), ConsensusLogError> {
        if term <= self.term {
            return Err(ConsensusLogError::StaleTerm);
        }
        if !self.nodes.contains(&leader) {
            return Err(ConsensusLogError::UnknownNode);
        }
        self.term = term;
        self.leader = Some(leader);
        Ok(())
    }

    /// Appends `entry` stamped with the current term; returns its index.
    pub fn append(&mut self, entry: E) -> u64 {
        self.entries.push((self.term, entry));
        let index = self.last_index();
        if let Some(leader) = &self.leader
            && self.nodes.contains(leader)
        {
            let leader = leader.clone();
            self.match_indexes.insert(leader, index);
        }
        index
    }

    /// Records that `node` holds every entry up to `up_to_index`.
    ///
    /// Match indexes only move forward and never past the last entry.
    /// Returns whether the node's match index grew; an unregistered
    /// node is ignored and returns `false`.
    pub fn record_ack(&mut self, node: &N, up_to_index: u64) -> bool {
        if !self.nodes.contains(node) {
            return false;
        }
        let clamped = up_to_index.min(self.last_index());
        let stored = self.match_indexes.entry(node.clone()).or_insert(0);
        if clamped <= *stored {
            return false;
        }
        *stored = clamped;
        true
    }

    /// Returns the highest index a strict majority has acknowledged.
    ///
    /// An empty registry commits nothing, so the result is 0.
    #[must_use]
    pub fn commit_index(&self) -> u64 {
        if self.nodes.is_empty() {
            return 0;
        }
        let mut matched: Vec<u64> = self
            .nodes
            .iter()
            .map(|node| self.match_indexes.get(node).copied().unwrap_or(0))
            .collect();
        matched.sort_unstable();
        let majority = self
            .nodes
            .len()
            .checked_div(2)
            .unwrap_or(0)
            .saturating_add(1);
        let position = matched.len().saturating_sub(majority);
        matched.get(position).copied().unwrap_or(0)
    }

    /// Returns the `(term, entry)` pair at 1-based `index`, if present.
    #[must_use]
    pub fn entry(&self, index: u64) -> Option<&(u64, E)> {
        let position = usize::try_from(index).ok()?.checked_sub(1)?;
        self.entries.get(position)
    }

    /// Returns the number of entries in the log.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the log holds no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the index of the last entry, or 0 when empty.
    #[must_use]
    pub fn last_index(&self) -> u64 {
        u64::try_from(self.entries.len()).unwrap_or(u64::MAX)
    }

    /// Returns the current term; 0 before the first `begin_term`.
    #[must_use]
    pub const fn current_term(&self) -> u64 {
        self.term
    }

    /// Drops every entry after `index` and clamps match indexes to it.
    pub fn truncate_after(&mut self, index: u64) {
        let keep = usize::try_from(index).unwrap_or(usize::MAX);
        self.entries.truncate(keep);
        let last = self.last_index();
        for matched in self.match_indexes.values_mut() {
            *matched = (*matched).min(last);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_needs_a_strict_majority_and_the_leader_counts_itself()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut log = three_nodes()?;
        log.begin_term(1, "a")?;
        log.append("one");
        log.append("two");
        // Only the leader has both entries: one of three is no majority.
        assert_eq!(log.commit_index(), 0);
        assert!(log.record_ack(&"b", 1));
        assert_eq!(log.commit_index(), 1);
        assert!(log.record_ack(&"b", 2));
        assert_eq!(log.commit_index(), 2);
        Ok(())
    }

    #[test]
    fn acks_are_monotonic_clamped_and_unknown_nodes_ignored()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut log = three_nodes()?;
        log.begin_term(1, "a")?;
        log.append("one");
        assert!(!log.record_ack(&"z", 1));
        assert!(log.record_ack(&"b", 99));
        assert_eq!(log.commit_index(), 1);
        assert!(!log.record_ack(&"b", 0));
        assert_eq!(log.commit_index(), 1);
        Ok(())
    }

    #[test]
    fn stale_terms_and_unknown_leaders_change_nothing() -> Result<(), Box<dyn std::error::Error>> {
        let mut log = three_nodes()?;
        assert_eq!(log.begin_term(0, "a"), Err(ConsensusLogError::StaleTerm));
        log.begin_term(2, "a")?;
        assert_eq!(log.begin_term(2, "b"), Err(ConsensusLogError::StaleTerm));
        assert_eq!(log.begin_term(3, "z"), Err(ConsensusLogError::UnknownNode));
        assert_eq!(log.current_term(), 2);
        Ok(())
    }

    #[test]
    fn entries_are_one_based_and_stamped_with_their_term() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut log = three_nodes()?;
        assert!(log.is_empty());
        log.begin_term(1, "a")?;
        assert_eq!(log.append("one"), 1);
        log.begin_term(2, "b")?;
        assert_eq!(log.append("two"), 2);
        assert_eq!(log.entry(0), None);
        assert_eq!(log.entry(1), Some(&(1, "one")));
        assert_eq!(log.entry(2), Some(&(2, "two")));
        assert_eq!(log.entry(3), None);
        assert_eq!(log.len(), 2);
        assert_eq!(log.last_index(), 2);
        Ok(())
    }

    #[test]
    fn truncate_after_drops_the_suffix_and_clamps_commit() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut log = three_nodes()?;
        log.begin_term(1, "a")?;
        log.append("one");
        log.append("two");
        log.append("three");
        assert!(log.record_ack(&"b", 3));
        assert_eq!(log.commit_index(), 3);
        log.truncate_after(1);
        assert_eq!(log.len(), 1);
        assert_eq!(log.entry(2), None);
        assert_eq!(log.commit_index(), 1);
        Ok(())
    }

    #[test]
    fn empty_registry_commits_nothing() {
        let mut log: ConsensusLog<&str, u64> = ConsensusLog::new();
        assert_eq!(log.append(7), 1);
        assert_eq!(log.commit_index(), 0);
        assert!(!log.record_ack(&"a", 1));
    }

    fn three_nodes() -> Result<ConsensusLog<&'static str, &'static str>, Box<dyn std::error::Error>>
    {
        let mut log = ConsensusLog::new();
        for node in ["a", "b", "c"] {
            log.register_node(node)
                .map_err(|rejected| format!("duplicate node {rejected}"))?;
        }
        Ok(log)
    }
}
