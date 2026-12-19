//! Longest ordered sequence of common elements.

use std::alloc::Layout;

/// Matching table exceeds its configured cell budget or representable range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchTableLimit;

/// Finds corresponding original indices of a longest common subsequence.
///
/// Both coordinates increase strictly and index equal elements. A tie at
/// unequal trailing elements skips the last left element before skipping
/// the last right element. Memory and work scale with
/// `(left.len() + 1) * (right.len() + 1)` table cells and row overhead.
///
/// # Errors
/// Rejects tables that exceed the supplied cell budget or representable size.
pub fn lcs_matches<T: Eq>(
    left: &[T],
    right: &[T],
    max_cells: usize,
) -> Result<Vec<(usize, usize)>, MatchTableLimit> {
    let rows = left.len().checked_add(1).ok_or(MatchTableLimit)?;
    let columns = right.len().checked_add(1).ok_or(MatchTableLimit)?;
    if rows.checked_mul(columns).ok_or(MatchTableLimit)? > max_cells {
        return Err(MatchTableLimit);
    }
    Layout::array::<usize>(columns).map_err(|_| MatchTableLimit)?;
    Layout::array::<Vec<usize>>(rows).map_err(|_| MatchTableLimit)?;

    let mut lengths = vec![vec![0_usize; columns]; rows];
    for (i, left_item) in left.iter().enumerate() {
        let next_i = i.saturating_add(1);
        for (j, right_item) in right.iter().enumerate() {
            let next_j = j.saturating_add(1);
            lengths[next_i][next_j] = if left_item == right_item {
                lengths[i][j].saturating_add(1)
            } else {
                lengths[next_i][j].max(lengths[i][next_j])
            };
        }
    }

    let mut i = left.len();
    let mut j = right.len();
    let mut matches = Vec::new();
    while i > 0 && j > 0 {
        let previous_i = i.saturating_sub(1);
        let previous_j = j.saturating_sub(1);
        if left[previous_i] == right[previous_j] {
            matches.push((previous_i, previous_j));
            i = previous_i;
            j = previous_j;
        } else if lengths[previous_i][j] >= lengths[i][previous_j] {
            i = previous_i;
        } else {
            j = previous_j;
        }
    }
    matches.reverse();
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_common_elements_in_input_order_with_repetitions() {
        assert_eq!(
            lcs_matches(b"abca", b"acba", 25),
            Ok(vec![(0, 0), (1, 2), (3, 3)])
        );
    }

    #[test]
    fn retains_equal_trailing_elements_when_repeated() {
        assert_eq!(lcs_matches(b"aa", b"a", 6), Ok(vec![(1, 0)]));
    }

    #[test]
    fn empty_or_disjoint_inputs_have_no_matches() {
        assert_eq!(lcs_matches(b"", b"abc", 4), Ok(vec![]));
        assert_eq!(lcs_matches(b"ab", b"xy", 9), Ok(vec![]));
    }

    #[test]
    fn protects_the_configured_table_limit() {
        assert_eq!(lcs_matches(b"abc", b"def", 15), Err(MatchTableLimit));
        assert!(lcs_matches(b"abc", b"def", 16).is_ok());
    }

    #[test]
    fn rejects_oversized_rows_and_row_tables_even_for_zero_sized_elements() {
        let many = vec![(); usize::MAX / size_of::<usize>()];
        assert_eq!(lcs_matches(&[], &many, usize::MAX), Err(MatchTableLimit));
        assert_eq!(lcs_matches(&many, &[], usize::MAX), Err(MatchTableLimit));
    }

    #[test]
    fn compares_binary_triplets_against_every_subsequence() {
        for left_bits in 0..8_u8 {
            for right_bits in 0..8_u8 {
                let left = [1, 2, 4].map(|bit| u8::from(left_bits & bit != 0));
                let right = [1, 2, 4].map(|bit| u8::from(right_bits & bit != 0));
                let mut best = 0;
                for mask in 0..8_u8 {
                    let candidate: Vec<_> = left
                        .iter()
                        .zip([1, 2, 4])
                        .filter(|(_, bit)| mask & bit != 0)
                        .map(|(&value, _)| value)
                        .collect();
                    let mut rest = right.iter();
                    if candidate.iter().all(|value| rest.any(|item| item == value)) {
                        best = best.max(candidate.len());
                    }
                }
                let matches = lcs_matches(&left, &right, 16).expect("small table");
                assert_eq!(matches.len(), best);
                assert!(
                    matches
                        .windows(2)
                        .all(|pair| pair[0].0 < pair[1].0 && pair[0].1 < pair[1].1)
                );
                assert!(matches.iter().all(|&(i, j)| left[i] == right[j]));
            }
        }
    }
}
