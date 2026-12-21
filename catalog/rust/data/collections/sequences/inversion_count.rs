//! Count pairs of values that appear in reverse sorted order.

/// Count pairs of values that appear in reverse sorted order.
///
/// Equal values are not inversions; uses merge counting with O(n log n) comparisons.
// Merge indexes stay within their slices, and n choose two fits u128 on supported hosts.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn inversion_count<T: Ord + Copy>(values: &[T]) -> u128 {
    fn count<T: Ord + Copy>(items: &mut [T], scratch: &mut [T]) -> u128 {
        if items.len() < 2 {
            return 0;
        }
        let middle = items.len() / 2;
        let (left, right) = items.split_at_mut(middle);
        let (left_buf, right_buf) = scratch.split_at_mut(middle);
        let mut inversions = count(left, left_buf) + count(right, right_buf);
        let (mut i, mut j) = (0, 0);
        for cell in scratch.iter_mut() {
            match (left.get(i), right.get(j)) {
                (Some(&a), Some(&b)) if a <= b => {
                    *cell = a;
                    i += 1;
                }
                (Some(_), Some(&b)) => {
                    *cell = b;
                    j += 1;
                    inversions += (left.len() - i) as u128;
                }
                (Some(&a), None) => {
                    *cell = a;
                    i += 1;
                }
                (None, Some(&b)) => {
                    *cell = b;
                    j += 1;
                }
                (None, None) => break,
            }
        }
        items.copy_from_slice(scratch);
        inversions
    }
    let mut items = values.to_vec();
    let mut scratch = items.clone();
    count(&mut items, &mut scratch)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_inversions_across_merge_halves() {
        assert_eq!(inversion_count(&[3, 1, 2, 1]), 4);
    }

    #[test]
    fn ignores_equal_values() {
        assert_eq!(inversion_count(&[1, 1, 2, 2]), 0);
    }

    #[test]
    fn matches_all_pairs_for_small_sequences() {
        for encoded in 0..243_u32 {
            let values = std::array::from_fn::<_, 5, _>(|index| {
                encoded / 3_u32.pow(u32::try_from(index).expect("small index")) % 3
            });
            let mut expected = 0;
            for (index, value) in values.iter().enumerate() {
                expected += values
                    .iter()
                    .skip(index + 1)
                    .filter(|other| value > *other)
                    .count();
            }
            assert_eq!(inversion_count(&values), expected as u128);
        }
    }
}
