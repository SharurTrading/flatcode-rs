//! Count anonymous arrivals against a deadline, reusable across generations.

use std::fmt;

/// A barrier needs at least one party.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroParties;

impl fmt::Display for ZeroParties {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("barrier parties must be positive")
    }
}

impl std::error::Error for ZeroParties {}

/// The current generation is still waiting, so it cannot be reset yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StillWaiting;

impl fmt::Display for StillWaiting {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("barrier generation is still waiting")
    }
}

impl std::error::Error for StillWaiting {}

/// State of the coordinator's current generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarrierState {
    /// Arrivals are still short of the party count.
    Waiting {
        /// How many arrivals counted so far.
        arrived: usize,
        /// How many arrivals release the barrier.
        parties: usize,
    },
    /// Every party arrived in time; released stays latched until reset.
    Released,
    /// The deadline passed before every party arrived.
    Expired,
    /// The generation already released; further arrivals change nothing.
    AlreadyFinished,
}

/// A reusable deadline barrier over anonymous arrival counts.
///
/// Unlike a named-participant generation barrier, arrivals carry no
/// identity, so the caller itself must ensure each party arrives at
/// most once per generation. The coordinator adds the deadline: it
/// releases only when the party count is reached at or before
/// `deadline_tick`, expires once the tick passes unreleased, and a
/// finished generation (released or expired) can be reset for the
/// next one. Ticks come from the caller's clock and are expected to
/// be nondecreasing.
#[derive(Debug)]
pub struct BarrierCoordinator {
    parties: usize,
    deadline_tick: u64,
    arrived: usize,
    released: bool,
    generation: u64,
}

impl BarrierCoordinator {
    /// Creates generation 0 waiting for `parties` arrivals by `deadline_tick`.
    ///
    /// # Errors
    /// Returns an error if `parties` is zero.
    pub fn new(parties: usize, deadline_tick: u64) -> Result<Self, ZeroParties> {
        if parties == 0 {
            return Err(ZeroParties);
        }
        Ok(Self {
            parties,
            deadline_tick,
            arrived: 0,
            released: false,
            generation: 0,
        })
    }

    /// Counts one arrival at `now_tick` and reports the resulting state.
    ///
    /// An arrival after the deadline is not counted and reports
    /// [`BarrierState::Expired`]; an arrival after release reports
    /// [`BarrierState::AlreadyFinished`]. The arrival that reaches the
    /// party count at or before the deadline reports
    /// [`BarrierState::Released`].
    pub fn arrive(&mut self, now_tick: u64) -> BarrierState {
        if self.released {
            return BarrierState::AlreadyFinished;
        }
        if now_tick > self.deadline_tick {
            return BarrierState::Expired;
        }
        self.arrived = self.arrived.saturating_add(1);
        if self.arrived >= self.parties {
            self.released = true;
            return BarrierState::Released;
        }
        BarrierState::Waiting {
            arrived: self.arrived,
            parties: self.parties,
        }
    }

    /// Reports the current state at `now_tick` without counting an arrival.
    ///
    /// Expiry is computed from the tick, so a generation that will
    /// never release reads [`BarrierState::Expired`] as soon as the
    /// tick passes the deadline.
    #[must_use]
    pub fn state(&self, now_tick: u64) -> BarrierState {
        if self.released {
            BarrierState::Released
        } else if now_tick > self.deadline_tick {
            BarrierState::Expired
        } else {
            BarrierState::Waiting {
                arrived: self.arrived,
                parties: self.parties,
            }
        }
    }

    /// Starts the next generation with a fresh deadline and zero arrivals.
    ///
    /// The generation counter advances by one, saturating at
    /// `u64::MAX`. `now_tick` decides whether a waiting generation has
    /// already expired.
    ///
    /// # Errors
    /// Returns [`StillWaiting`] without changing anything when the
    /// current generation has neither released nor expired at `now_tick`.
    pub fn reset(&mut self, new_deadline_tick: u64, now_tick: u64) -> Result<(), StillWaiting> {
        if !self.released && now_tick <= self.deadline_tick {
            return Err(StillWaiting);
        }
        self.deadline_tick = new_deadline_tick;
        self.arrived = 0;
        self.released = false;
        self.generation = self.generation.saturating_add(1);
        Ok(())
    }

    /// Returns the current generation number, starting at 0.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// Returns how many arrivals counted in the current generation.
    #[must_use]
    pub const fn arrived(&self) -> usize {
        self.arrived
    }

    /// Returns how many arrivals release the barrier.
    #[must_use]
    pub const fn parties(&self) -> usize {
        self.parties
    }

    /// Returns the current generation's deadline tick.
    #[must_use]
    pub const fn deadline_tick(&self) -> u64 {
        self.deadline_tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_rejects_zero_parties() {
        assert_eq!(
            BarrierCoordinator::new(0, 100).expect_err("no parties"),
            ZeroParties
        );
        let coordinator = BarrierCoordinator::new(1, 100).expect("one party");
        assert_eq!(coordinator.parties(), 1);
        assert_eq!(coordinator.generation(), 0);
        assert_eq!(coordinator.deadline_tick(), 100);
    }

    #[test]
    fn releases_when_the_last_party_arrives_in_time() {
        let mut coordinator = BarrierCoordinator::new(3, 10).expect("valid");
        assert_eq!(
            coordinator.arrive(1),
            BarrierState::Waiting {
                arrived: 1,
                parties: 3
            }
        );
        assert_eq!(
            coordinator.arrive(2),
            BarrierState::Waiting {
                arrived: 2,
                parties: 3
            }
        );
        // Arriving exactly at the deadline still releases.
        assert_eq!(coordinator.arrive(10), BarrierState::Released);
        assert_eq!(coordinator.state(10), BarrierState::Released);
        assert_eq!(coordinator.arrived(), 3);
    }

    #[test]
    fn arrivals_after_release_are_already_finished() {
        let mut coordinator = BarrierCoordinator::new(1, 10).expect("valid");
        assert_eq!(coordinator.arrive(0), BarrierState::Released);
        assert_eq!(coordinator.arrive(0), BarrierState::AlreadyFinished);
        // Release stays latched even past the deadline.
        assert_eq!(coordinator.arrive(99), BarrierState::AlreadyFinished);
        assert_eq!(coordinator.state(99), BarrierState::Released);
        assert_eq!(coordinator.arrived(), 1);
    }

    #[test]
    fn deadline_passing_expires_an_unreleased_barrier() {
        let mut coordinator = BarrierCoordinator::new(2, 10).expect("valid");
        assert_eq!(
            coordinator.arrive(5),
            BarrierState::Waiting {
                arrived: 1,
                parties: 2
            }
        );
        assert_eq!(coordinator.state(11), BarrierState::Expired);
        // A late arrival reports expiry and is not counted.
        assert_eq!(coordinator.arrive(11), BarrierState::Expired);
        assert_eq!(coordinator.arrived(), 1);
        assert_eq!(coordinator.state(u64::MAX), BarrierState::Expired);
    }

    #[test]
    fn reset_is_rejected_while_still_waiting() {
        let mut coordinator = BarrierCoordinator::new(2, 10).expect("valid");
        assert_eq!(coordinator.reset(20, 5), Err(StillWaiting));
        let _arrived = coordinator.arrive(5);
        assert_eq!(coordinator.reset(20, 10), Err(StillWaiting));
        assert_eq!(coordinator.generation(), 0);
        assert_eq!(coordinator.deadline_tick(), 10);
        assert_eq!(coordinator.arrived(), 1);
    }

    #[test]
    fn reset_after_release_starts_the_next_generation() {
        let mut coordinator = BarrierCoordinator::new(1, 10).expect("valid");
        assert_eq!(coordinator.arrive(1), BarrierState::Released);
        assert_eq!(coordinator.reset(50, 1), Ok(()));
        assert_eq!(coordinator.generation(), 1);
        assert_eq!(coordinator.deadline_tick(), 50);
        assert_eq!(coordinator.arrived(), 0);
        assert_eq!(
            coordinator.state(1),
            BarrierState::Waiting {
                arrived: 0,
                parties: 1
            }
        );
        assert_eq!(coordinator.arrive(50), BarrierState::Released);
    }

    #[test]
    fn reset_after_expiry_starts_the_next_generation() {
        let mut coordinator = BarrierCoordinator::new(2, 10).expect("valid");
        assert_eq!(coordinator.reset(30, 11), Ok(()));
        assert_eq!(coordinator.generation(), 1);
        assert_eq!(coordinator.deadline_tick(), 30);
        assert_eq!(
            coordinator.arrive(30),
            BarrierState::Waiting {
                arrived: 1,
                parties: 2
            }
        );
        assert_eq!(coordinator.state(31), BarrierState::Expired);
    }
}
