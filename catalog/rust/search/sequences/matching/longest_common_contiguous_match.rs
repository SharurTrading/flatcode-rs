//! Find the longest contiguous matching segment shared by two sequences.

/// Find the longest contiguous matching segment shared by two sequences.
///
/// Cell budget bounds all pair comparisons; ties favor the earliest ending left segment, then earliest ending right segment.
#[must_use]
pub fn longest_common_contiguous_match<T: Eq>(
    left: &[T],
    right: &[T],
    max_cells: usize,
) -> Option<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    if left.is_empty() || right.is_empty() {
        return Some((0..0, 0..0));
    }
    let comparisons = left.len().checked_mul(right.len())?;
    if comparisons > max_cells {
        return None;
    }
    let width = right.len().checked_add(1)?;
    let mut previous = Vec::new();
    previous.try_reserve_exact(width).ok()?;
    previous.resize(width, 0_usize);
    let mut current = Vec::new();
    current.try_reserve_exact(width).ok()?;
    current.resize(width, 0_usize);
    let (mut best, mut left_end, mut right_end) = (0_usize, 0_usize, 0_usize);
    for (i, a) in left.iter().enumerate() {
        for (j, b) in right.iter().enumerate() {
            let end = j.checked_add(1)?;
            let length = if a == b {
                previous[j].checked_add(1)?
            } else {
                0
            };
            current[end] = length;
            if length > best {
                best = length;
                left_end = i.checked_add(1)?;
                right_end = end;
            }
        }
        std::mem::swap(&mut previous, &mut current);
    }
    Some((
        left_end.checked_sub(best)?..left_end,
        right_end.checked_sub(best)?..right_end,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_contiguous_segment_not_subsequence() {
        assert_eq!(
            longest_common_contiguous_match(b"abXcdY", b"zzcdZ", 30),
            Some((3..5, 2..4))
        );
    }

    #[test]
    fn returns_empty_match_for_disjoint_data() {
        assert_eq!(
            longest_common_contiguous_match(b"abc", b"xyz", 9),
            Some((0..0, 0..0))
        );
    }

    #[test]
    fn handles_empty_input_without_allocating_a_table() {
        let large = vec![(); usize::MAX];
        assert_eq!(
            longest_common_contiguous_match(&[], &large, 0),
            Some((0..0, 0..0))
        );
        assert_eq!(
            longest_common_contiguous_match(&large, &[], 0),
            Some((0..0, 0..0))
        );
    }

    #[test]
    fn enforces_comparison_budget() {
        assert_eq!(longest_common_contiguous_match(b"abc", b"xyz", 8), None);
    }
}
