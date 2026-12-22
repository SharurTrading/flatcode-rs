//! Two-phase commit voting with a caller-supplied vote deadline.

use std::fmt;
use std::hash::Hash;

/// A participant could not be added; the key is returned to the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddError<K> {
    /// The key is already a participant.
    Duplicate(K),
    /// Voting has already begun, so the participant set is fixed.
    AlreadyBegun(K),
}

impl<K> fmt::Display for AddError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(_) => formatter.write_str("participant already exists"),
            Self::AlreadyBegun(_) => formatter.write_str("voting has already begun"),
        }
    }
}

impl<K: fmt::Debug> std::error::Error for AddError<K> {}

/// Voting could not begin.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BeginError {
    /// At least one participant is required.
    NoParticipants,
    /// Voting has already begun.
    AlreadyBegun,
}

impl fmt::Display for BeginError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoParticipants => formatter.write_str("no participants"),
            Self::AlreadyBegun => formatter.write_str("voting has already begun"),
        }
    }
}

impl std::error::Error for BeginError {}

/// Outcome of recording one vote.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VoteOutcome {
    /// The vote was recorded.
    Recorded,
    /// The key is not a participant.
    UnknownParticipant,
    /// The participant has already voted.
    AlreadyVoted,
    /// Voting has not begun.
    NotBegun,
    /// A commit or abort decision is already latched.
    AlreadyDecided,
}

/// The commit decision at a given tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Voting has not begun.
    NotBegun,
    /// Votes are still outstanding and the deadline has not passed.
    Undecided {
        /// Number of participants who have not voted.
        pending: usize,
    },
    /// Every participant voted to commit.
    Commit,
    /// A participant voted against, or the deadline passed with votes pending.
    Abort,
}

/// Collects one vote per participant toward a commit or abort decision.
///
/// Participants are added before voting begins. A single vote against
/// latches [`Decision::Abort`] immediately; unanimous votes for latch
/// [`Decision::Commit`]. After the vote deadline, pending votes read as an
/// abort. This models the local decision only; message delivery and
/// persistence belong to the caller.
///
/// ```
/// use app_components::two_phase_commit::{Decision, TwoPhaseCommit};
/// let mut commit = TwoPhaseCommit::default();
/// commit.add_participant("a")?;
/// commit.add_participant("b")?;
/// commit.begin(100)?;
/// commit.vote(&"a", true);
/// assert_eq!(commit.decision(100), Decision::Undecided { pending: 1 });
/// commit.vote(&"b", true);
/// assert_eq!(commit.decision(100), Decision::Commit);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct TwoPhaseCommit<K: Eq + Hash + Clone> {
    participants: Vec<(K, Option<bool>)>,
    vote_deadline_tick: Option<u64>,
    latched: Option<Decision>,
}

impl<K: Eq + Hash + Clone> Default for TwoPhaseCommit<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> TwoPhaseCommit<K> {
    /// Creates an empty round with no participants.
    #[must_use]
    pub fn new() -> Self {
        Self {
            participants: Vec::new(),
            vote_deadline_tick: None,
            latched: None,
        }
    }

    /// Adds a participant before voting begins.
    ///
    /// # Errors
    /// Returns the key if it duplicates a participant or voting has begun.
    pub fn add_participant(&mut self, key: K) -> Result<(), AddError<K>> {
        if self.vote_deadline_tick.is_some() {
            return Err(AddError::AlreadyBegun(key));
        }
        if self
            .participants
            .iter()
            .any(|(existing, _)| existing == &key)
        {
            return Err(AddError::Duplicate(key));
        }
        self.participants.push((key, None));
        Ok(())
    }

    /// Fixes the participant set and opens voting until `vote_deadline_tick`.
    ///
    /// # Errors
    /// Returns an error with no participants or if voting already began.
    pub fn begin(&mut self, vote_deadline_tick: u64) -> Result<(), BeginError> {
        if self.vote_deadline_tick.is_some() {
            return Err(BeginError::AlreadyBegun);
        }
        if self.participants.is_empty() {
            return Err(BeginError::NoParticipants);
        }
        self.vote_deadline_tick = Some(vote_deadline_tick);
        Ok(())
    }

    /// Records the vote for `key`, latching the decision when it is final.
    pub fn vote(&mut self, key: &K, commit: bool) -> VoteOutcome {
        if self.vote_deadline_tick.is_none() {
            return VoteOutcome::NotBegun;
        }
        if self.latched.is_some() {
            return VoteOutcome::AlreadyDecided;
        }
        let Some((_, ballot)) = self
            .participants
            .iter_mut()
            .find(|(existing, _)| existing == key)
        else {
            return VoteOutcome::UnknownParticipant;
        };
        if ballot.is_some() {
            return VoteOutcome::AlreadyVoted;
        }
        *ballot = Some(commit);
        if !commit {
            self.latched = Some(Decision::Abort);
        } else if self.votes_cast() == self.participants.len() {
            self.latched = Some(Decision::Commit);
        }
        VoteOutcome::Recorded
    }

    /// Reports the decision as of `now_tick`.
    ///
    /// A latched decision always wins. Otherwise, pending votes past the
    /// deadline read as [`Decision::Abort`]; at exactly the deadline the
    /// round is still undecided.
    #[must_use]
    pub fn decision(&self, now_tick: u64) -> Decision {
        let Some(deadline) = self.vote_deadline_tick else {
            return Decision::NotBegun;
        };
        if let Some(latched) = self.latched {
            return latched;
        }
        let pending = self.participants.len().saturating_sub(self.votes_cast());
        if pending > 0 && now_tick > deadline {
            Decision::Abort
        } else {
            Decision::Undecided { pending }
        }
    }

    /// Returns the number of participants.
    #[must_use]
    pub fn participant_count(&self) -> usize {
        self.participants.len()
    }

    /// Returns the number of recorded votes.
    #[must_use]
    pub fn votes_cast(&self) -> usize {
        self.participants
            .iter()
            .filter(|(_, ballot)| ballot.is_some())
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn begun() -> TwoPhaseCommit<&'static str> {
        let mut commit = TwoPhaseCommit::new();
        commit.add_participant("a").expect("first participant");
        commit.add_participant("b").expect("second participant");
        commit.begin(10).expect("has participants");
        commit
    }

    #[test]
    fn duplicate_and_late_participants_return_their_key() {
        let mut commit = TwoPhaseCommit::new();
        commit.add_participant("a").expect("first participant");
        assert_eq!(commit.add_participant("a"), Err(AddError::Duplicate("a")));
        commit.begin(10).expect("has participants");
        assert_eq!(
            commit.add_participant("b"),
            Err(AddError::AlreadyBegun("b"))
        );
        assert_eq!(commit.participant_count(), 1);
    }

    #[test]
    fn begin_requires_participants_and_happens_once() {
        let mut commit: TwoPhaseCommit<&str> = TwoPhaseCommit::new();
        assert_eq!(commit.begin(10), Err(BeginError::NoParticipants));
        assert_eq!(commit.decision(0), Decision::NotBegun);
        commit.add_participant("a").expect("first participant");
        commit.begin(10).expect("has participants");
        assert_eq!(commit.begin(10), Err(BeginError::AlreadyBegun));
    }

    #[test]
    fn voting_before_begin_and_by_unknown_keys_is_rejected() {
        let mut commit = TwoPhaseCommit::new();
        commit.add_participant("a").expect("first participant");
        assert_eq!(commit.vote(&"a", true), VoteOutcome::NotBegun);
        commit.begin(10).expect("has participants");
        assert_eq!(commit.vote(&"z", true), VoteOutcome::UnknownParticipant);
        assert_eq!(commit.votes_cast(), 0);
    }

    #[test]
    fn unanimous_yes_votes_latch_commit() {
        let mut commit = begun();
        assert_eq!(commit.vote(&"a", true), VoteOutcome::Recorded);
        assert_eq!(commit.vote(&"a", true), VoteOutcome::AlreadyVoted);
        assert_eq!(commit.decision(5), Decision::Undecided { pending: 1 });
        assert_eq!(commit.vote(&"b", true), VoteOutcome::Recorded);
        assert_eq!(commit.decision(5), Decision::Commit);
        assert_eq!(commit.decision(99), Decision::Commit);
    }

    #[test]
    fn one_no_vote_latches_abort_immediately() {
        let mut commit = begun();
        assert_eq!(commit.vote(&"b", false), VoteOutcome::Recorded);
        assert_eq!(commit.decision(0), Decision::Abort);
        assert_eq!(commit.vote(&"a", true), VoteOutcome::AlreadyDecided);
        assert_eq!(commit.votes_cast(), 1);
    }

    #[test]
    fn pending_votes_abort_only_after_the_deadline() {
        let mut commit = begun();
        assert_eq!(commit.vote(&"a", true), VoteOutcome::Recorded);
        assert_eq!(commit.decision(10), Decision::Undecided { pending: 1 });
        assert_eq!(commit.decision(11), Decision::Abort);
    }
}
