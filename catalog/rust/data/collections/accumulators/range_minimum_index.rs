//! Precompute an immutable sparse table for constant-time minimum queries over contiguous ranges.

/// Failure to construct a range minimum table.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeIndexError {
    /// The table would exceed the caller's cell budget.
    BudgetExceeded,
    /// The host cannot represent or allocate the requested table.
    Capacity,
}

/// Sparse table storing source positions rather than copies of source values.
pub struct RangeMinimumIndex<'a, T> {
    values: &'a [T],
    levels: Vec<Vec<usize>>,
}

impl<'a, T: Ord> RangeMinimumIndex<'a, T> {
    /// Build an immutable range index bounded by the caller's table-cell limit.
    ///
    /// # Errors
    /// Reports an exceeded cell budget separately from a failed allocation.
    pub fn new(values: &'a [T], max_cells: usize) -> Result<Self, RangeIndexError> {
        use RangeIndexError::{BudgetExceeded, Capacity};

        let mut remaining = max_cells.checked_sub(values.len()).ok_or(BudgetExceeded)?;
        let mut first = Vec::new();
        first
            .try_reserve_exact(values.len())
            .map_err(|_| Capacity)?;
        first.extend(0..values.len());
        let mut levels = Vec::new();
        levels.try_reserve(1).map_err(|_| Capacity)?;
        levels.push(first);
        let mut span = 1_usize;
        while let Some(double) = span.checked_mul(2).filter(|&double| double <= values.len()) {
            let count = values
                .len()
                .checked_sub(double)
                .and_then(|n| n.checked_add(1))
                .ok_or(Capacity)?;
            remaining = remaining.checked_sub(count).ok_or(BudgetExceeded)?;
            levels.try_reserve(1).map_err(|_| Capacity)?;
            let previous = levels.last().ok_or(Capacity)?;
            let mut level = Vec::new();
            level.try_reserve_exact(count).map_err(|_| Capacity)?;
            for (&left, &right) in previous.iter().zip(&previous[span..]) {
                level.push(if values[left] <= values[right] {
                    left
                } else {
                    right
                });
            }
            levels.push(level);
            span = double;
        }
        Ok(Self { values, levels })
    }

    /// Borrow the earliest minimum from a nonempty valid half-open range.
    #[must_use]
    pub fn minimum(&self, start: usize, end: usize) -> Option<&'a T> {
        if start >= end || end > self.values.len() {
            return None;
        }
        let length = end.checked_sub(start)?;
        let level = usize::try_from(length.ilog2()).ok()?;
        let span = 1_usize.checked_shl(u32::try_from(level).ok()?)?;
        let positions = self.levels.get(level)?;
        let left = *positions.get(start)?;
        let right = *positions.get(end.checked_sub(span)?)?;
        self.values.get(if self.values[left] <= self.values[right] {
            left
        } else {
            right
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_direct_minimum_for_every_range() {
        let values = [5, 3, 4, 1, 6, 1, 8];
        let index = RangeMinimumIndex::new(&values, 100).expect("within budget");
        for start in 0..values.len() {
            for end in start + 1..=values.len() {
                assert_eq!(index.minimum(start, end), values[start..end].iter().min());
            }
        }
    }

    #[test]
    fn returns_the_first_minimum_when_values_tie() {
        let values = [4, 1, 2, 1, 3];
        let index = RangeMinimumIndex::new(&values, 11).unwrap();
        let earliest = &values[1];
        assert!(std::ptr::eq(index.minimum(0, 5).unwrap(), earliest));
    }

    #[test]
    fn rejects_an_unrepresentable_table_for_zero_sized_values() {
        let values = [(); usize::MAX];
        assert_eq!(
            RangeMinimumIndex::new(&values, usize::MAX).err(),
            Some(RangeIndexError::Capacity)
        );
    }

    #[test]
    fn rejects_an_insufficient_cell_budget() {
        assert_eq!(
            RangeMinimumIndex::new(&[1, 2, 3], 3).err(),
            Some(RangeIndexError::BudgetExceeded)
        );
    }

    #[test]
    fn rejects_empty_and_out_of_bounds_queries() {
        let index = RangeMinimumIndex::new(&[1, 2, 3], 10).expect("within budget");
        assert_eq!(index.minimum(0, 0), None);
        assert_eq!(index.minimum(0, 4), None);
    }
}
