//! Find the shortest contiguous segment whose nonnegative sum reaches the target.

/// Find the shortest contiguous segment whose nonnegative sum reaches the target.
///
/// Earlier ranges win length ties; zero target returns an empty range at zero.
#[must_use]
pub fn shortest_nonnegative_sum_span(
    values: &[u64],
    target: u128,
) -> Option<std::ops::Range<usize>> {
    if target == 0 {
        return Some(0..0);
    }
    let (mut start, mut sum) = (0_usize, 0_u128);
    let mut best: Option<std::ops::Range<usize>> = None;
    for (index, &value) in values.iter().enumerate() {
        sum = sum.checked_add(u128::from(value))?;
        let end = index.checked_add(1)?;
        while sum >= target {
            let length = end.checked_sub(start)?;
            if best.as_ref().is_none_or(|prior| length < prior.len()) {
                best = Some(start..end);
            }
            sum = sum.checked_sub(u128::from(*values.get(start)?))?;
            start = start.checked_add(1)?;
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shortest_window_by_shrinking_left_boundary() {
        assert_eq!(
            shortest_nonnegative_sum_span(&[1, 2, 1, 6, 2], 7),
            Some(2..4)
        );
    }

    #[test]
    fn prefers_earliest_equal_length_and_handles_no_solution() {
        assert_eq!(
            [
                shortest_nonnegative_sum_span(&[2, 2, 2], 4),
                shortest_nonnegative_sum_span(&[1, 2], 4)
            ],
            [Some(0..2), None]
        );
    }
}
