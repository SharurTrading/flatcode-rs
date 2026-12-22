//! Weighted random index selection from caller-supplied randomness.

/// Returns the summed weight, or `None` when the sum overflows.
///
/// An empty slice sums to `Some(0)`.
///
/// ```
/// use app_components::weighted_choice::total_weight;
/// assert_eq!(total_weight(&[1, 2, 3]), Some(6));
/// assert_eq!(total_weight(&[u64::MAX, 1]), None);
/// ```
#[must_use]
pub fn total_weight(weights: &[u64]) -> Option<u64> {
    let mut total = 0_u64;
    for &weight in weights {
        total = total.checked_add(weight)?;
    }
    Some(total)
}

/// Picks an index with probability proportional to its weight.
///
/// The caller supplies `random`; the pick is `random` reduced modulo the
/// total weight, so any source of `u64` values works. Entries with zero
/// weight are never chosen. Returns `None` for an empty slice, a zero
/// total, or a total that overflows.
///
/// ```
/// use app_components::weighted_choice::weighted_index;
/// assert_eq!(weighted_index(&[0, 5, 5], 0), Some(1));
/// assert_eq!(weighted_index(&[0, 5, 5], 9), Some(2));
/// assert_eq!(weighted_index(&[], 0), None);
/// ```
#[must_use]
pub fn weighted_index(weights: &[u64], random: u64) -> Option<usize> {
    let total = total_weight(weights)?;
    if total == 0 {
        return None;
    }
    let pick = random.checked_rem(total)?;
    let mut cumulative = 0_u64;
    for (index, &weight) in weights.iter().enumerate() {
        cumulative = cumulative.checked_add(weight)?;
        if pick < cumulative {
            return Some(index);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn total_weight_sums_and_rejects_overflow() {
        assert_eq!(total_weight(&[]), Some(0));
        assert_eq!(total_weight(&[1, 2, 3]), Some(6));
        assert_eq!(total_weight(&[u64::MAX]), Some(u64::MAX));
        assert_eq!(total_weight(&[u64::MAX, 1]), None);
    }

    #[test]
    fn empty_or_zero_total_picks_nothing() {
        assert_eq!(weighted_index(&[], 0), None);
        assert_eq!(weighted_index(&[0, 0], 3), None);
        assert_eq!(weighted_index(&[u64::MAX, 1], 0), None);
    }

    #[test]
    fn picks_first_index_whose_cumulative_weight_exceeds_the_pick() {
        let weights = [2, 3, 5];
        assert_eq!(weighted_index(&weights, 0), Some(0));
        assert_eq!(weighted_index(&weights, 1), Some(0));
        assert_eq!(weighted_index(&weights, 2), Some(1));
        assert_eq!(weighted_index(&weights, 4), Some(1));
        assert_eq!(weighted_index(&weights, 5), Some(2));
        assert_eq!(weighted_index(&weights, 9), Some(2));
    }

    #[test]
    fn random_values_wrap_by_the_total() {
        let weights = [2, 3, 5];
        assert_eq!(weighted_index(&weights, 10), Some(0));
        assert_eq!(weighted_index(&weights, 12), Some(1));
        assert_eq!(weighted_index(&weights, 25), Some(2));
        assert_eq!(weighted_index(&weights, u64::MAX), Some(2));
    }

    #[test]
    fn zero_weight_entries_are_never_chosen() {
        let weights = [0, 4, 0, 4, 0];
        for random in 0..8_u64 {
            let picked = weighted_index(&weights, random).expect("positive total");
            assert!(picked == 1 || picked == 3, "picked {picked}");
        }
        assert_eq!(weighted_index(&weights, 0), Some(1));
        assert_eq!(weighted_index(&weights, 4), Some(3));
    }

    #[test]
    fn single_entry_always_picked() {
        assert_eq!(weighted_index(&[7], 0), Some(0));
        assert_eq!(weighted_index(&[7], u64::MAX), Some(0));
    }
}
