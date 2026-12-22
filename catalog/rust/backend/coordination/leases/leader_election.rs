//! Single-owner leader election over a fixed voter registry and terms.

use std::collections::{HashMap, HashSet};
use std::fmt;
use std::hash::Hash;

/// Why a campaign could not open a new term.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElectionError {
    /// The candidate is not a registered voter.
    UnknownNode,
}

impl fmt::Display for ElectionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownNode => formatter.write_str("candidate is not a registered voter"),
        }
    }
}

impl std::error::Error for ElectionError {}

/// Outcome of one [`LeaderElection::grant_vote`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoteOutcome {
    /// The vote was recorded for the candidate in the current term.
    Granted,
    /// The voter already cast its one vote in this term.
    AlreadyVotedInTerm,
    /// The vote names a term that is not the current term.
    StaleTerm,
    /// The voter is not registered.
    UnknownVoter,
    /// The candidate is not registered.
    UnknownCandidate,
    /// A leader was already elected in this term.
    AlreadyDecided,
}

/// Majority election over registered voters, one vote per voter per term.
///
/// A campaign opens a new term, clears every earlier vote and leader, and
/// records the candidate's vote for itself. Once a term is open any
/// registered node may receive votes, campaigning or not; the first
/// candidate to hold more than half the registered voters becomes leader
/// for the term and later votes read [`VoteOutcome::AlreadyDecided`].
/// Votes before any campaign, when the term is still 0, read
/// [`VoteOutcome::StaleTerm`], as does any vote naming another term.
///
/// ```
/// use app_components::leader_election::{LeaderElection, VoteOutcome};
/// let mut election = LeaderElection::new();
/// election.register_voter("a")?;
/// election.register_voter("b")?;
/// election.register_voter("c")?;
/// let term = election.campaign(&"a")?;
/// assert_eq!(election.grant_vote(&"b", term, &"a"), VoteOutcome::Granted);
/// assert_eq!(election.leader(), Some(&"a"));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct LeaderElection<N: Eq + Hash + Clone> {
    voters: HashSet<N>,
    votes: HashMap<N, N>,
    leader: Option<N>,
    term: u64,
}

impl<N: Eq + Hash + Clone> Default for LeaderElection<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<N: Eq + Hash + Clone> LeaderElection<N> {
    /// Creates an election with no voters, term 0, and no leader.
    #[must_use]
    pub fn new() -> Self {
        Self {
            voters: HashSet::new(),
            votes: HashMap::new(),
            leader: None,
            term: 0,
        }
    }

    /// Registers one voter, returning it back when already registered.
    ///
    /// # Errors
    /// Returns the node unchanged when it is already a voter.
    pub fn register_voter(&mut self, node: N) -> Result<(), N> {
        if self.voters.contains(&node) {
            return Err(node);
        }
        self.voters.insert(node);
        Ok(())
    }

    /// Opens a new term for `candidate` and returns the new term number.
    ///
    /// Term numbers saturate at `u64::MAX`. Earlier votes and any leader
    /// are cleared, and the candidate votes for itself, which elects it
    /// immediately when it is the only voter.
    ///
    /// # Errors
    /// Returns [`ElectionError::UnknownNode`] when the candidate is not a
    /// registered voter; the term, votes, and leader stay unchanged.
    pub fn campaign(&mut self, candidate: &N) -> Result<u64, ElectionError> {
        if !self.voters.contains(candidate) {
            return Err(ElectionError::UnknownNode);
        }
        self.term = self.term.saturating_add(1);
        self.votes.clear();
        self.leader = None;
        self.votes.insert(candidate.clone(), candidate.clone());
        self.update_leader(candidate);
        Ok(self.term)
    }

    /// Records `voter`'s vote for `candidate` in `term`.
    ///
    /// Checks apply in order: stale term, already decided, unknown voter,
    /// unknown candidate, then the one-vote-per-voter rule. A granted vote
    /// that takes the candidate past half the voters elects it.
    pub fn grant_vote(&mut self, voter: &N, term: u64, candidate: &N) -> VoteOutcome {
        if term != self.term || self.term == 0 {
            return VoteOutcome::StaleTerm;
        }
        if self.leader.is_some() {
            return VoteOutcome::AlreadyDecided;
        }
        if !self.voters.contains(voter) {
            return VoteOutcome::UnknownVoter;
        }
        if !self.voters.contains(candidate) {
            return VoteOutcome::UnknownCandidate;
        }
        if self.votes.contains_key(voter) {
            return VoteOutcome::AlreadyVotedInTerm;
        }
        self.votes.insert(voter.clone(), candidate.clone());
        self.update_leader(candidate);
        VoteOutcome::Granted
    }

    /// Returns the leader elected in the current term, if any.
    #[must_use]
    pub fn leader(&self) -> Option<&N> {
        self.leader.as_ref()
    }

    /// Returns the current term; 0 before the first campaign.
    #[must_use]
    pub const fn current_term(&self) -> u64 {
        self.term
    }

    /// Returns how many votes `candidate` holds in the current term.
    #[must_use]
    pub fn votes_for(&self, candidate: &N) -> usize {
        self.votes
            .values()
            .filter(|choice| *choice == candidate)
            .count()
    }

    /// Returns the votes needed to win: half the voters, rounded down, plus one.
    #[must_use]
    pub fn majority_threshold(&self) -> usize {
        self.voters
            .len()
            .checked_div(2)
            .unwrap_or(0)
            .saturating_add(1)
    }

    /// Returns how many voters are registered.
    #[must_use]
    pub fn voter_count(&self) -> usize {
        self.voters.len()
    }

    fn update_leader(&mut self, candidate: &N) {
        if self.votes_for(candidate) >= self.majority_threshold() {
            self.leader = Some(candidate.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_voter_registration_returns_the_node() {
        let mut election = three_voters();
        assert_eq!(election.register_voter("a"), Err("a"));
        assert_eq!(election.voter_count(), 3);
        assert_eq!(election.register_voter("d"), Ok(()));
        assert_eq!(election.voter_count(), 4);
    }

    fn three_voters() -> LeaderElection<&'static str> {
        let mut election = LeaderElection::new();
        assert_eq!(election.register_voter("a"), Ok(()));
        assert_eq!(election.register_voter("b"), Ok(()));
        assert_eq!(election.register_voter("c"), Ok(()));
        election
    }

    #[test]
    fn majority_of_votes_elects_the_candidate() {
        let mut election = three_voters();
        assert_eq!(election.majority_threshold(), 2);
        let term = election.campaign(&"a").expect("registered candidate");
        assert_eq!(term, 1);
        assert_eq!(election.current_term(), 1);
        assert_eq!(election.votes_for(&"a"), 1);
        assert_eq!(election.leader(), None);
        assert_eq!(election.grant_vote(&"b", term, &"a"), VoteOutcome::Granted);
        assert_eq!(election.votes_for(&"a"), 2);
        assert_eq!(election.leader(), Some(&"a"));
        assert_eq!(
            election.grant_vote(&"c", term, &"a"),
            VoteOutcome::AlreadyDecided
        );
    }

    #[test]
    fn votes_before_any_campaign_and_wrong_terms_are_stale() {
        let mut election = three_voters();
        assert_eq!(election.grant_vote(&"b", 0, &"a"), VoteOutcome::StaleTerm);
        let term = election.campaign(&"a").expect("registered candidate");
        assert_eq!(
            election.grant_vote(&"b", term.saturating_add(1), &"a"),
            VoteOutcome::StaleTerm
        );
        assert_eq!(election.grant_vote(&"b", 0, &"a"), VoteOutcome::StaleTerm);
        assert_eq!(election.votes_for(&"a"), 1);
        assert_eq!(election.leader(), None);
    }

    #[test]
    fn one_vote_per_voter_and_unknown_nodes_are_rejected() {
        let mut election = three_voters();
        let term = election.campaign(&"a").expect("registered candidate");
        assert_eq!(
            election.grant_vote(&"a", term, &"b"),
            VoteOutcome::AlreadyVotedInTerm
        );
        assert_eq!(election.grant_vote(&"b", term, &"c"), VoteOutcome::Granted);
        assert_eq!(
            election.grant_vote(&"b", term, &"a"),
            VoteOutcome::AlreadyVotedInTerm
        );
        assert_eq!(
            election.grant_vote(&"x", term, &"a"),
            VoteOutcome::UnknownVoter
        );
        assert_eq!(
            election.grant_vote(&"c", term, &"x"),
            VoteOutcome::UnknownCandidate
        );
        assert_eq!(election.campaign(&"x"), Err(ElectionError::UnknownNode));
        assert_eq!(election.current_term(), term);
    }

    #[test]
    fn new_campaign_clears_votes_leader_and_advances_term() {
        let mut election = three_voters();
        let first = election.campaign(&"a").expect("registered candidate");
        assert_eq!(election.grant_vote(&"b", first, &"a"), VoteOutcome::Granted);
        assert_eq!(election.leader(), Some(&"a"));
        let second = election.campaign(&"c").expect("registered candidate");
        assert_eq!(second, first.saturating_add(1));
        assert_eq!(election.leader(), None);
        assert_eq!(election.votes_for(&"a"), 0);
        assert_eq!(election.votes_for(&"c"), 1);
        assert_eq!(
            election.grant_vote(&"b", first, &"c"),
            VoteOutcome::StaleTerm
        );
        // A non-campaigning registered node may still receive votes.
        assert_eq!(
            election.grant_vote(&"b", second, &"a"),
            VoteOutcome::Granted
        );
        assert_eq!(
            election.grant_vote(&"a", second, &"a"),
            VoteOutcome::Granted
        );
        assert_eq!(election.leader(), Some(&"a"));
    }

    #[test]
    fn sole_voter_elects_itself_by_campaigning() {
        let mut election = LeaderElection::new();
        assert_eq!(election.majority_threshold(), 1);
        assert_eq!(election.register_voter("only"), Ok(()));
        assert_eq!(election.majority_threshold(), 1);
        let term = election.campaign(&"only").expect("registered candidate");
        assert_eq!(election.leader(), Some(&"only"));
        assert_eq!(
            election.grant_vote(&"only", term, &"only"),
            VoteOutcome::AlreadyDecided
        );
    }
}
