//! Track named participant arrivals in reusable, explicitly numbered barrier phases.

use std::collections::BTreeSet;

/// Barrier construction or transition error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BarrierError {
    /// No participants or duplicate participant identity.
    Participants,
    /// Arrival is for a different generation.
    Generation,
    /// Arrival belongs to an unknown participant.
    Unknown,
    /// The participant already arrived.
    Duplicate,
    /// Current phase lacks required arrivals.
    Incomplete,
    /// Next generation cannot be represented.
    Exhausted,
}

/// Named-participant generation barrier.
pub struct GenerationBarrier<K: Ord> {
    participants: BTreeSet<K>,
    arrived: BTreeSet<K>,
    generation: u64,
}

impl<K: Ord + Clone> GenerationBarrier<K> {
    /// Create generation zero from distinct expected participants.
    ///
    /// # Errors
    /// Rejects empty groups or repeated participant identities.
    pub fn new(participants: &[K]) -> Result<Self, BarrierError> {
        let set: BTreeSet<_> = participants.iter().cloned().collect();
        if set.is_empty() || set.len() != participants.len() {
            return Err(BarrierError::Participants);
        }
        Ok(Self {
            participants: set,
            arrived: BTreeSet::new(),
            generation: 0,
        })
    }

    /// Register an arrival and report whether all participants have arrived.
    ///
    /// # Errors
    /// Rejects arrivals for stale or future generations, unknown participants and duplicates.
    pub fn arrive(&mut self, generation: u64, member: &K) -> Result<bool, BarrierError> {
        if generation != self.generation {
            return Err(BarrierError::Generation);
        }
        if !self.participants.contains(member) {
            return Err(BarrierError::Unknown);
        }
        if !self.arrived.insert(member.clone()) {
            return Err(BarrierError::Duplicate);
        }
        Ok(self.arrived.len() == self.participants.len())
    }

    /// Advance a complete phase and reset arrivals.
    ///
    /// # Errors
    /// Rejects incomplete phases and generation overflow without altering state.
    pub fn advance(&mut self) -> Result<u64, BarrierError> {
        if self.arrived.len() != self.participants.len() {
            return Err(BarrierError::Incomplete);
        }
        let next = self
            .generation
            .checked_add(1)
            .ok_or(BarrierError::Exhausted)?;
        self.arrived.clear();
        self.generation = next;
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_only_after_all_distinct_arrivals() {
        let mut barrier = GenerationBarrier::new(&[1, 2]).expect("valid");
        assert_eq!(barrier.arrive(0, &1), Ok(false));
        assert_eq!(barrier.arrive(0, &1), Err(BarrierError::Duplicate));
        assert_eq!(barrier.advance(), Err(BarrierError::Incomplete));
        assert_eq!(barrier.arrive(0, &2), Ok(true));
        assert_eq!(barrier.advance(), Ok(1));
    }

    #[test]
    fn rejects_stale_arrivals_and_resets_for_new_phase() {
        let mut barrier = GenerationBarrier::new(&[1]).expect("valid");
        assert_eq!(barrier.arrive(0, &1), Ok(true));
        assert_eq!(barrier.advance(), Ok(1));
        assert_eq!(barrier.arrive(0, &1), Err(BarrierError::Generation));
        assert_eq!(barrier.arrive(1, &2), Err(BarrierError::Unknown));
        assert_eq!(barrier.arrive(1, &1), Ok(true));
    }
}
