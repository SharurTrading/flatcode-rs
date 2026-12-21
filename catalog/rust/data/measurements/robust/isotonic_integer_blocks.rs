//! Fit nondecreasing weighted means to ordered observations using adjacent-violator pooling.

use std::{num::NonZeroU32, ops::Range};

/// A contiguous fitted block with exact rational mean.
#[derive(Debug, PartialEq, Eq)]
pub struct IsotonicBlock {
    /// Original positions included in this block.
    pub span: Range<usize>,
    /// Sum of sample times weight.
    pub weighted_sum: i128,
    /// Total positive weight.
    pub weight_sum: u128,
}

/// Fit nondecreasing blocks; returns None if widened arithmetic is unrepresentable.
#[must_use]
pub fn isotonic_integer_blocks(samples: &[(i32, NonZeroU32)]) -> Option<Vec<IsotonicBlock>> {
    let mut blocks: Vec<IsotonicBlock> = Vec::new();
    for (index, &(sample, weight)) in samples.iter().enumerate() {
        let mut current = IsotonicBlock {
            span: index..index.checked_add(1)?,
            weighted_sum: i128::from(sample).checked_mul(i128::from(weight.get()))?,
            weight_sum: u128::from(weight.get()),
        };
        while let Some(previous) = blocks.last() {
            let left_mean = previous
                .weighted_sum
                .checked_mul(i128::try_from(current.weight_sum).ok()?)?;
            let right_mean = current
                .weighted_sum
                .checked_mul(i128::try_from(previous.weight_sum).ok()?)?;
            if left_mean <= right_mean {
                break;
            }
            let previous = blocks.pop()?;
            current.span.start = previous.span.start;
            current.weighted_sum = current.weighted_sum.checked_add(previous.weighted_sum)?;
            current.weight_sum = current.weight_sum.checked_add(previous.weight_sum)?;
        }
        blocks.push(current);
    }
    Some(blocks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pools_decreasing_adjacent_means() {
        let one = NonZeroU32::MIN;
        let two = NonZeroU32::new(2).expect("positive");
        assert_eq!(
            isotonic_integer_blocks(&[(1, one), (5, two), (2, one), (6, one)]),
            Some(vec![
                IsotonicBlock {
                    span: 0..1,
                    weighted_sum: 1,
                    weight_sum: 1
                },
                IsotonicBlock {
                    span: 1..3,
                    weighted_sum: 12,
                    weight_sum: 3
                },
                IsotonicBlock {
                    span: 3..4,
                    weighted_sum: 6,
                    weight_sum: 1
                },
            ])
        );
    }

    #[test]
    fn reconsiders_earlier_blocks_after_merging() {
        let one = NonZeroU32::MIN;
        assert_eq!(
            isotonic_integer_blocks(&[(4, one), (5, one), (0, one)]),
            Some(vec![IsotonicBlock {
                span: 0..3,
                weighted_sum: 9,
                weight_sum: 3
            },])
        );
    }
}
