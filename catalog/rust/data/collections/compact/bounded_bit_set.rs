//! Represent exact membership in a bounded zero-based integer universe using packed machine words.

/// Exact bounded set of zero-based positions.
pub struct BoundedBitSet {
    universe: usize,
    words: Vec<u64>,
}

impl BoundedBitSet {
    /// Construct an empty set, returning None on allocation failure.
    #[must_use]
    pub fn new(universe: usize) -> Option<Self> {
        let count = universe.div_ceil(64);
        let mut words = Vec::new();
        words.try_reserve_exact(count).ok()?;
        words.resize(count, 0);
        Some(Self { universe, words })
    }

    /// Check membership; invalid indexes return None.
    #[must_use]
    pub fn contains(&self, index: usize) -> Option<bool> {
        if index >= self.universe {
            return None;
        }
        Some(self.words.get(index / 64)? & (1_u64 << (index % 64)) != 0)
    }

    /// Insert an index; returns whether it was absent before insertion.
    pub fn insert(&mut self, index: usize) -> Option<bool> {
        if index >= self.universe {
            return None;
        }
        let word = self.words.get_mut(index / 64)?;
        let mask = 1_u64 << (index % 64);
        let changed = *word & mask == 0;
        *word |= mask;
        Some(changed)
    }

    /// Remove an index; returns whether it was present before removal.
    pub fn remove(&mut self, index: usize) -> Option<bool> {
        if index >= self.universe {
            return None;
        }
        let word = self.words.get_mut(index / 64)?;
        let mask = 1_u64 << (index % 64);
        let changed = *word & mask != 0;
        *word &= !mask;
        Some(changed)
    }

    /// Count members of the set.
    #[must_use]
    pub fn cardinality(&self) -> usize {
        self.words
            .iter()
            .map(|word| word.count_ones() as usize)
            .sum()
    }

    /// Iterate through current members in ascending order.
    pub fn indexes(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.universe).filter(|&index| self.contains(index) == Some(true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_membership_across_word_boundaries() {
        let mut set = BoundedBitSet::new(130).expect("small set");
        assert_eq!(set.insert(0), Some(true));
        assert_eq!(set.insert(64), Some(true));
        assert_eq!(set.insert(129), Some(true));
        assert_eq!(set.insert(64), Some(false));
        assert_eq!(set.cardinality(), 3);
        assert_eq!(set.indexes().collect::<Vec<_>>(), [0, 64, 129]);
    }

    #[test]
    fn removal_and_out_of_range_are_distinct() {
        let mut set = BoundedBitSet::new(3).expect("small set");
        assert_eq!(set.remove(0), Some(false));
        assert_eq!(set.insert(0), Some(true));
        assert_eq!(set.remove(0), Some(true));
        assert_eq!(set.contains(0), Some(false));
        assert_eq!(set.insert(3), None);
    }
}
