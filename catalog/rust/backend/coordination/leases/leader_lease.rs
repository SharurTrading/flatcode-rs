//! Lease-bound leadership: an elected leader holds office only while its lease lives.

use crate::leader_election::{ElectionError, LeaderElection, VoteOutcome};
use crate::lease_renewal::{LeaseRenewal, LeaseState};
use std::fmt;
use std::hash::Hash;

pub use crate::lease_renewal::LeaseRenewalConfigError;

/// Why a campaign could not open a new term.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LeaderLeaseError {
    /// A different leader still holds an unexpired lease.
    LeadershipHeld,
    /// The candidate is not a registered voter.
    UnknownNode,
}

impl From<ElectionError> for LeaderLeaseError {
    fn from(error: ElectionError) -> Self {
        match error {
            ElectionError::UnknownNode => Self::UnknownNode,
        }
    }
}

impl fmt::Display for LeaderLeaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LeadershipHeld => {
                formatter.write_str("a different leader holds an unexpired lease")
            }
            Self::UnknownNode => formatter.write_str("candidate is not a registered voter"),
        }
    }
}

impl std::error::Error for LeaderLeaseError {}

/// The caller is not the currently elected leader.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotLeader;

impl fmt::Display for NotLeader {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("node is not the current leader")
    }
}

impl std::error::Error for NotLeader {}

/// Combines majority election with a lease the winner must keep renewing.
///
/// Winning an election starts a lease at the tick the deciding vote (or
/// a self-electing campaign) was recorded. [`LeaderLease::leader`]
/// reports no leader once that lease expires, even though the election
/// still names the winner: expiry is the step-down signal, and only
/// then may a different node campaign. The current leader may campaign
/// again at any time to open a fresh term. The leader renews through
/// [`LeaderLease::heartbeat`], which extends the lease only inside its
/// renewal window, following the underlying lease semantics.
///
/// ```
/// use app_components::leader_lease::LeaderLease;
/// let mut lease = LeaderLease::new(100, 10)?;
/// lease.register_voter("a")?;
/// lease.register_voter("b")?;
/// lease.register_voter("c")?;
/// let term = lease.campaign(&"a", 0)?;
/// lease.grant_vote(&"b", term, &"a", 5);
/// assert_eq!(lease.leader(50), Some(&"a"));
/// assert_eq!(lease.leader(500), None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct LeaderLease<N: Eq + Hash + Clone> {
    election: LeaderElection<N>,
    lease: Option<LeaseRenewal>,
    lease_duration_ticks: u64,
    renew_before_ticks: u64,
}

impl<N: Eq + Hash + Clone> LeaderLease<N> {
    /// Creates an election whose winners hold a lease of `lease_duration_ticks`.
    ///
    /// # Errors
    /// Returns the lease configuration error when the duration is zero
    /// or the renewal lead time is not below the duration.
    pub fn new(
        lease_duration_ticks: u64,
        renew_before_ticks: u64,
    ) -> Result<Self, LeaseRenewalConfigError> {
        // Validate once now so starting a lease at election time cannot fail.
        let _validated = LeaseRenewal::new(0, lease_duration_ticks, renew_before_ticks)?;
        Ok(Self {
            election: LeaderElection::new(),
            lease: None,
            lease_duration_ticks,
            renew_before_ticks,
        })
    }

    /// Registers one voter, returning it back when already registered.
    ///
    /// # Errors
    /// Returns the node unchanged when it is already a voter.
    pub fn register_voter(&mut self, node: N) -> Result<(), N> {
        self.election.register_voter(node)
    }

    /// Opens a new term for `candidate` as of `now_tick`.
    ///
    /// Campaigning is refused while a different leader's lease is
    /// unexpired at `now_tick`. A campaign that elects the candidate
    /// outright (a single-voter electorate) starts its lease at
    /// `now_tick`; any other successful campaign clears the old lease.
    ///
    /// # Errors
    /// Returns [`LeaderLeaseError::LeadershipHeld`] while another
    /// leader's lease lives, or [`LeaderLeaseError::UnknownNode`] when
    /// the candidate is not registered.
    pub fn campaign(&mut self, candidate: &N, now_tick: u64) -> Result<u64, LeaderLeaseError> {
        if let Some(leader) = self.election.leader()
            && leader != candidate
            && !self.lease_expired(now_tick)
        {
            return Err(LeaderLeaseError::LeadershipHeld);
        }
        let term = self.election.campaign(candidate)?;
        if self.election.leader().is_some() {
            self.start_lease(now_tick);
        } else {
            self.lease = None;
        }
        Ok(term)
    }

    /// Records a vote as of `now_tick`; a deciding vote starts the lease.
    ///
    /// When this vote elects a leader where there was none, the new
    /// leader's lease is granted at `now_tick`.
    pub fn grant_vote(
        &mut self,
        voter: &N,
        term: u64,
        candidate: &N,
        now_tick: u64,
    ) -> VoteOutcome {
        let had_leader = self.election.leader().is_some();
        let outcome = self.election.grant_vote(voter, term, candidate);
        if !had_leader && self.election.leader().is_some() {
            self.start_lease(now_tick);
        }
        outcome
    }

    /// Renews the leader's lease when renewal is due at `now_tick`.
    ///
    /// Returns the lease state after any renewal. An expired lease
    /// reports [`LeaseState::Expired`] so the former leader steps down
    /// instead of acting on stale authority.
    ///
    /// # Errors
    /// Returns [`NotLeader`] when `node` is not the elected leader or
    /// no lease exists.
    pub fn heartbeat(&mut self, node: &N, now_tick: u64) -> Result<LeaseState, NotLeader> {
        if self.election.leader() != Some(node) {
            return Err(NotLeader);
        }
        let Some(lease) = &mut self.lease else {
            return Err(NotLeader);
        };
        if lease.state(now_tick) == LeaseState::RenewalDue && lease.renew(now_tick).is_err() {
            return Ok(LeaseState::Expired);
        }
        Ok(lease.state(now_tick))
    }

    /// Returns the leader whose lease is unexpired at `now_tick`.
    #[must_use]
    pub fn leader(&self, now_tick: u64) -> Option<&N> {
        if self.lease_expired(now_tick) {
            return None;
        }
        self.election.leader()
    }

    /// Returns the current lease state, or `None` before any election.
    #[must_use]
    pub fn lease_state(&self, now_tick: u64) -> Option<LeaseState> {
        self.lease.as_ref().map(|lease| lease.state(now_tick))
    }

    /// Returns the current election term; 0 before the first campaign.
    #[must_use]
    pub const fn current_term(&self) -> u64 {
        self.election.current_term()
    }

    fn lease_expired(&self, now_tick: u64) -> bool {
        self.election.leader().is_some()
            && self.lease_state(now_tick) != Some(LeaseState::Active)
            && self.lease_state(now_tick) != Some(LeaseState::RenewalDue)
    }

    fn start_lease(&mut self, now_tick: u64) {
        self.lease =
            LeaseRenewal::new(now_tick, self.lease_duration_ticks, self.renew_before_ticks).ok();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_lease_timing_is_rejected_at_construction() {
        assert_eq!(
            LeaderLease::<&str>::new(0, 0).err(),
            Some(LeaseRenewalConfigError::ZeroDuration)
        );
        assert_eq!(
            LeaderLease::<&str>::new(10, 10).err(),
            Some(LeaseRenewalConfigError::RenewBeforeNotBelowDuration)
        );
    }

    #[test]
    fn deciding_vote_starts_the_leaders_lease() -> Result<(), Box<dyn std::error::Error>> {
        let mut lease = three_voters()?;
        let term = lease.campaign(&"a", 0)?;
        assert_eq!(lease.leader(0), None);
        assert_eq!(lease.lease_state(0), None);
        assert_eq!(lease.grant_vote(&"b", term, &"a", 5), VoteOutcome::Granted);
        assert_eq!(lease.leader(5), Some(&"a"));
        assert_eq!(lease.lease_state(5), Some(LeaseState::Active));
        Ok(())
    }

    #[test]
    fn rival_campaign_is_refused_while_the_lease_lives_then_allowed_after_expiry()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut lease = three_voters()?;
        let term = lease.campaign(&"a", 0)?;
        lease.grant_vote(&"b", term, &"a", 0);
        assert_eq!(
            lease.campaign(&"b", 50),
            Err(LeaderLeaseError::LeadershipHeld)
        );
        // The lease granted at 0 for 100 ticks expires at tick 100.
        assert_eq!(lease.leader(100), None);
        let new_term = lease.campaign(&"b", 100)?;
        assert_eq!(new_term, term.saturating_add(1));
        Ok(())
    }

    #[test]
    fn current_leader_may_campaign_again_for_a_new_term() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut lease = three_voters()?;
        let term = lease.campaign(&"a", 0)?;
        lease.grant_vote(&"b", term, &"a", 0);
        let next = lease.campaign(&"a", 10)?;
        assert_eq!(next, term.saturating_add(1));
        assert_eq!(lease.current_term(), next);
        // The fresh term has no leader or lease until votes decide it.
        assert_eq!(lease.leader(10), None);
        assert_eq!(lease.lease_state(10), None);
        Ok(())
    }

    #[test]
    fn heartbeat_renews_only_in_the_renewal_window() -> Result<(), Box<dyn std::error::Error>> {
        let mut lease = three_voters()?;
        let term = lease.campaign(&"a", 0)?;
        lease.grant_vote(&"b", term, &"a", 0);
        // Active heartbeat changes nothing; expiry stays at 100.
        assert_eq!(lease.heartbeat(&"a", 10), Ok(LeaseState::Active));
        assert_eq!(lease.leader(99), Some(&"a"));
        // Renewal-due heartbeat extends one period, to expiry 200.
        assert_eq!(lease.heartbeat(&"a", 95), Ok(LeaseState::Active));
        assert_eq!(lease.leader(150), Some(&"a"));
        assert_eq!(lease.leader(200), None);
        Ok(())
    }

    #[test]
    fn heartbeat_from_a_follower_or_after_expiry_reports_the_outcome()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut lease = three_voters()?;
        let term = lease.campaign(&"a", 0)?;
        lease.grant_vote(&"b", term, &"a", 0);
        assert_eq!(lease.heartbeat(&"b", 10), Err(NotLeader));
        assert_eq!(lease.heartbeat(&"a", 100), Ok(LeaseState::Expired));
        assert_eq!(
            lease.campaign(&"z", 100),
            Err(LeaderLeaseError::UnknownNode)
        );
        Ok(())
    }

    fn three_voters() -> Result<LeaderLease<&'static str>, Box<dyn std::error::Error>> {
        let mut lease = LeaderLease::new(100, 10)?;
        for node in ["a", "b", "c"] {
            lease
                .register_voter(node)
                .map_err(|rejected| format!("duplicate voter {rejected}"))?;
        }
        Ok(lease)
    }
}
