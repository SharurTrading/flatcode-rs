//! Maintain an approximate membership filter from caller-supplied stable hash positions.

use crate::bounded_bit_set::BoundedBitSet;
use std::num::NonZeroUsize;

/// Approximate membership filter, with hash selection delegated to the caller.
pub struct ProbabilisticMembershipBits {
    bits: BoundedBitSet,
    size: NonZeroUsize,
    hash_count: NonZeroUsize,
}

impl ProbabilisticMembershipBits {
    /// Construct an empty filter with caller-selected bounds.
    #[must_use]
    pub fn new(bits: NonZeroUsize, hash_count: NonZeroUsize) -> Option<Self> {
        Some(Self {
            bits: BoundedBitSet::new(bits.get())?,
            size: bits,
            hash_count,
        })
    }

    /// Mark all supplied positions, rejecting invalid positions atomically.
    pub fn insert(&mut self, positions: &[usize]) -> bool {
        if positions.len() != self.hash_count.get()
            || positions.iter().any(|&index| index >= self.size.get())
        {
            return false;
        }
        for &index in positions {
            self.bits.insert(index);
        }
        true
    }

    /// Check whether all supplied positions have previously been marked.
    #[must_use]
    pub fn possibly_contains(&self, positions: &[usize]) -> Option<bool> {
        if positions.len() != self.hash_count.get()
            || positions.iter().any(|&index| index >= self.size.get())
        {
            return None;
        }
        Some(
            positions
                .iter()
                .all(|&index| self.bits.contains(index) == Some(true)),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserted_key_positions_always_match() {
        let mut filter = ProbabilisticMembershipBits::new(
            NonZeroUsize::new(8).expect("positive"),
            NonZeroUsize::new(2).expect("positive"),
        )
        .expect("small");
        assert!(filter.insert(&[2, 5]));
        assert_eq!(filter.possibly_contains(&[2, 5]), Some(true));
        assert_eq!(filter.possibly_contains(&[2, 6]), Some(false));
    }

    #[test]
    fn invalid_insertion_does_not_mark_valid_prefix() {
        let size = NonZeroUsize::new(8).expect("positive");
        let hashes = NonZeroUsize::new(2).expect("positive");
        let mut filter = ProbabilisticMembershipBits::new(size, hashes).expect("small");
        assert!(!filter.insert(&[2, 8]));
        assert_eq!(filter.possibly_contains(&[2, 2]), Some(false));
        assert_eq!(filter.possibly_contains(&[2]), None);
    }
}
