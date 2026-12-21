//! Maintain mutable signed values with logarithmic prefix and range sums.

/// Invalid coordinate or arithmetic overflow.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SumError {
    /// Coordinate falls outside the represented sequence.
    Bounds,
    /// Point value, stored aggregate or query result cannot be represented in i128.
    Overflow,
}

/// Fenwick tree with atomic checked point increments.
pub struct FenwickSums {
    cells: Vec<i128>,
}

impl FenwickSums {
    /// Create a zero-initialized accumulator of the requested length.
    ///
    /// # Errors
    /// Returns an error if the length or allocation is excessive.
    pub fn new(length: usize) -> Result<Self, SumError> {
        let length = length.checked_add(1).ok_or(SumError::Bounds)?;
        let mut cells = Vec::new();
        cells
            .try_reserve_exact(length)
            .map_err(|_| SumError::Bounds)?;
        cells.resize(length, 0);
        Ok(Self { cells })
    }

    /// Increment one point, rejecting overflow without changing stored cells.
    ///
    /// # Errors
    /// Returns an error for invalid indexes, unrepresentable point values or unrepresentable stored aggregates.
    pub fn add(&mut self, index: usize, delta: i128) -> Result<(), SumError> {
        let mut position = index.checked_add(1).ok_or(SumError::Bounds)?;
        if position >= self.cells.len() {
            return Err(SumError::Bounds);
        }
        self.range(index, position)?
            .checked_add(delta)
            .ok_or(SumError::Overflow)?;
        let mut updates = Vec::new();
        while let Some(&prior) = self.cells.get(position) {
            updates.push((
                position,
                prior.checked_add(delta).ok_or(SumError::Overflow)?,
            ));
            let low = 1_usize << position.trailing_zeros();
            let Some(next) = position.checked_add(low) else {
                break;
            };
            position = next;
        }
        for (position, value) in updates {
            self.cells[position] = value;
        }
        Ok(())
    }

    /// Return the sum of values with indexes below end.
    ///
    /// # Errors
    /// Returns an error for invalid endpoints or unrepresentable sums.
    pub fn prefix(&self, end: usize) -> Result<i128, SumError> {
        let (sum, overflow) = self.prefix_components(end)?;
        if overflow == 0 {
            Ok(sum)
        } else {
            Err(SumError::Overflow)
        }
    }

    /// Return the sum over a half-open range.
    ///
    /// # Errors
    /// Returns an error for an invalid range or unrepresentable aggregate.
    pub fn range(&self, start: usize, end: usize) -> Result<i128, SumError> {
        if start > end {
            return Err(SumError::Bounds);
        }
        let (end_sum, end_overflow) = self.prefix_components(end)?;
        let (start_sum, start_overflow) = self.prefix_components(start)?;
        let (sum, overflowed) = end_sum.overflowing_sub(start_sum);
        let overflow = end_overflow
            .checked_sub(start_overflow)
            .ok_or(SumError::Overflow)?;
        let overflow = if overflowed {
            if start_sum < 0 {
                overflow.checked_add(1)
            } else {
                overflow.checked_sub(1)
            }
            .ok_or(SumError::Overflow)?
        } else {
            overflow
        };
        if overflow == 0 {
            Ok(sum)
        } else {
            Err(SumError::Overflow)
        }
    }

    // The prefix decomposes into at most usize::BITS signed terms. Each overflow
    // records a signed multiple of 2^128, so later cancellation can recover an exact sum.
    fn prefix_components(&self, end: usize) -> Result<(i128, i32), SumError> {
        if end >= self.cells.len() {
            return Err(SumError::Bounds);
        }
        let mut position = end;
        let mut sum = 0_i128;
        let mut overflow = 0_i32;
        while position != 0 {
            let cell = self.cells[position];
            let (next, overflowed) = sum.overflowing_add(cell);
            if overflowed {
                overflow = if cell > 0 {
                    overflow.checked_add(1)
                } else {
                    overflow.checked_sub(1)
                }
                .ok_or(SumError::Overflow)?;
            }
            sum = next;
            position &= position.saturating_sub(1);
        }
        Ok((sum, overflow))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_range_survives_unrepresentable_prefixes() {
        let mut sums = FenwickSums::new(7).expect("valid size");
        assert_eq!(sums.add(0, i128::MIN), Ok(()));
        assert_eq!(sums.add(4, i128::MAX), Ok(()));
        assert_eq!(sums.add(6, 1), Ok(()));
        assert_eq!(sums.prefix(7), Ok(0));
        assert_eq!(sums.range(4, 7), Err(SumError::Overflow));

        let mut sums = FenwickSums::new(3).expect("valid size");
        assert_eq!(sums.add(0, i128::MAX), Ok(()));
        assert_eq!(sums.add(2, 1), Ok(()));
        assert_eq!(sums.prefix(3), Err(SumError::Overflow));
        assert_eq!(sums.range(2, 3), Ok(1));
        assert_eq!(sums.range(3, 3), Ok(0));
    }

    #[test]
    fn rejects_overflowing_point_even_when_ancestor_sum_fits() {
        let mut sums = FenwickSums::new(2).expect("valid size");
        assert_eq!(sums.add(0, i128::MIN), Ok(()));
        assert_eq!(sums.add(1, i128::MAX), Ok(()));
        assert_eq!(sums.add(1, 1), Err(SumError::Overflow));
        assert_eq!(sums.range(1, 2), Ok(i128::MAX));
    }

    #[test]
    fn updates_prefix_and_range_sums() {
        let mut sums = FenwickSums::new(5).expect("valid size");
        assert_eq!(sums.add(1, 8), Ok(()));
        assert_eq!(sums.add(3, -2), Ok(()));
        assert_eq!(sums.prefix(2), Ok(8));
        assert_eq!(sums.range(2, 5), Ok(-2));
        assert_eq!(sums.range(1, 4), Ok(6));
    }

    #[test]
    fn overflowing_update_leaves_all_cells_unchanged() {
        let mut sums = FenwickSums::new(2).expect("valid size");
        assert_eq!(sums.add(0, i128::MAX), Ok(()));
        assert_eq!(sums.add(1, 1), Err(SumError::Overflow));
        assert_eq!(sums.range(1, 2), Ok(0));
    }

    #[test]
    fn rejects_out_of_range_coordinates() {
        let mut sums = FenwickSums::new(2).expect("valid size");
        assert_eq!(sums.add(2, 1), Err(SumError::Bounds));
        assert_eq!(sums.prefix(3), Err(SumError::Bounds));
        assert_eq!(sums.range(2, 1), Err(SumError::Bounds));
    }
}
