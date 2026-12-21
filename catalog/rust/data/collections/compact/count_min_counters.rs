//! Track approximate positive occurrence counts using multiple caller-supplied stable hash positions.

use std::num::NonZeroUsize;

/// Count-min sketch with checked atomic increments.
pub struct CountMinCounters {
    width: NonZeroUsize,
    depth: NonZeroUsize,
    cells: Vec<u64>,
}

impl CountMinCounters {
    /// Create a zeroed counter matrix bounded by the maximum cell count.
    #[must_use]
    pub fn new(width: NonZeroUsize, depth: NonZeroUsize, max_cells: usize) -> Option<Self> {
        let count = width.get().checked_mul(depth.get())?;
        if count > max_cells {
            return None;
        }
        let mut cells = Vec::new();
        cells.try_reserve_exact(count).ok()?;
        cells.resize(count, 0);
        Some(Self {
            width,
            depth,
            cells,
        })
    }

    fn indexes(&self, positions: &[usize]) -> Option<Vec<usize>> {
        if positions.len() != self.depth.get()
            || positions
                .iter()
                .any(|&position| position >= self.width.get())
        {
            return None;
        }
        positions
            .iter()
            .enumerate()
            .map(|(row, &column)| row.checked_mul(self.width.get())?.checked_add(column))
            .collect()
    }

    /// Increment every row's selected counter, rejecting invalid positions or overflow without partial mutation.
    pub fn add(&mut self, positions: &[usize], amount: u64) -> bool {
        let Some(indexes) = self.indexes(positions) else {
            return false;
        };
        if indexes
            .iter()
            .any(|&index| self.cells[index].checked_add(amount).is_none())
        {
            return false;
        }
        for index in indexes {
            self.cells[index] = self.cells[index].saturating_add(amount);
        }
        true
    }

    /// Return the minimum selected counter. Collisions can make this exceed the actual occurrence count.
    #[must_use]
    pub fn estimate(&self, positions: &[usize]) -> Option<u64> {
        self.indexes(positions)?
            .into_iter()
            .map(|index| self.cells[index])
            .min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estimates_recorded_count_and_collision_bias() {
        let width = NonZeroUsize::new(3).expect("positive");
        let depth = NonZeroUsize::new(2).expect("positive");
        let mut counters = CountMinCounters::new(width, depth, 6).expect("small");
        assert!(counters.add(&[0, 0], 4));
        assert!(counters.add(&[0, 1], 2));
        assert_eq!(counters.estimate(&[0, 0]), Some(4));
        assert!(counters.add(&[1, 0], 2));
        assert_eq!(counters.estimate(&[0, 0]), Some(6));
    }

    #[test]
    fn rejects_overflow_before_any_counter_changes() {
        let width = NonZeroUsize::new(2).expect("positive");
        let depth = NonZeroUsize::new(2).expect("positive");
        let mut counters = CountMinCounters::new(width, depth, 4).expect("small");
        assert!(counters.add(&[0, 0], u64::MAX));
        assert!(!counters.add(&[1, 0], 1));
        assert_eq!(counters.estimate(&[1, 1]), Some(0));
        assert_eq!(counters.estimate(&[1, 0]), Some(0));
    }

    #[test]
    fn validates_dimensions_and_positions() {
        let width = NonZeroUsize::new(2).expect("positive");
        let depth = NonZeroUsize::new(2).expect("positive");
        assert!(CountMinCounters::new(width, depth, 3).is_none());
        let mut counters = CountMinCounters::new(width, depth, 4).expect("small");
        assert!(!counters.add(&[2, 0], 1));
        assert_eq!(counters.estimate(&[0]), None);
    }
}
