//! Least-loaded selection among a few candidates (power of two choices).
//!
//! The caller draws a small set of candidate workers, typically two at
//! random, and places work on the least loaded of them. Sampling two
//! and taking the better balances load nearly as well as scanning all
//! workers, without contending on global load state.

/// Returns the less loaded of two candidate indexes into `loads`.
///
/// Ties and equal indexes resolve to `first`. Returns `None` when
/// either index is out of range.
#[must_use]
pub fn pick_less_loaded(loads: &[u64], first: usize, second: usize) -> Option<usize> {
    let first_load = loads.get(first)?;
    let second_load = loads.get(second)?;
    if second_load < first_load {
        Some(second)
    } else {
        Some(first)
    }
}

/// Returns the least loaded index among in-range `candidates`.
///
/// Candidates outside `loads` are skipped and ties resolve to the
/// earliest in candidate order. Returns `None` when no candidate is
/// in range.
#[must_use]
pub fn pick_among(loads: &[u64], candidates: &[usize]) -> Option<usize> {
    let mut best: Option<(usize, u64)> = None;
    for &candidate in candidates {
        let Some(&load) = loads.get(candidate) else {
            continue;
        };
        match best {
            Some((_, best_load)) if load >= best_load => {}
            _ => best = Some((candidate, load)),
        }
    }
    best.map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOADS: &[u64] = &[5, 1, 9, 1];

    #[test]
    fn picks_the_less_loaded_of_two() {
        assert_eq!(pick_less_loaded(LOADS, 0, 1), Some(1));
        assert_eq!(pick_less_loaded(LOADS, 1, 2), Some(1));
        assert_eq!(pick_less_loaded(LOADS, 2, 0), Some(0));
    }

    #[test]
    fn tie_and_equal_indexes_resolve_to_first() {
        assert_eq!(pick_less_loaded(LOADS, 1, 3), Some(1));
        assert_eq!(pick_less_loaded(LOADS, 3, 1), Some(3));
        assert_eq!(pick_less_loaded(LOADS, 2, 2), Some(2));
    }

    #[test]
    fn out_of_range_indexes_return_none() {
        assert_eq!(pick_less_loaded(LOADS, 0, 4), None);
        assert_eq!(pick_less_loaded(LOADS, 4, 0), None);
        assert_eq!(pick_less_loaded(&[], 0, 0), None);
    }

    #[test]
    fn pick_among_finds_the_least_loaded_candidate() {
        assert_eq!(pick_among(LOADS, &[0, 2, 3]), Some(3));
        assert_eq!(pick_among(LOADS, &[2]), Some(2));
        // The global minimum at index 1 is not a candidate here.
        assert_eq!(pick_among(LOADS, &[2, 0]), Some(0));
    }

    #[test]
    fn pick_among_skips_out_of_range_candidates() {
        assert_eq!(pick_among(LOADS, &[9, 2, 100]), Some(2));
        assert_eq!(pick_among(LOADS, &[9, 100]), None);
        assert_eq!(pick_among(LOADS, &[]), None);
        assert_eq!(pick_among(&[], &[0]), None);
    }

    #[test]
    fn pick_among_ties_follow_candidate_order() {
        assert_eq!(pick_among(LOADS, &[1, 3]), Some(1));
        assert_eq!(pick_among(LOADS, &[3, 1]), Some(3));
        assert_eq!(pick_among(LOADS, &[3, 3, 1]), Some(3));
    }

    #[test]
    fn pick_among_agrees_with_pick_less_loaded_for_pairs() {
        assert_eq!(pick_among(LOADS, &[0, 2]), pick_less_loaded(LOADS, 0, 2));
        assert_eq!(pick_among(LOADS, &[2, 0]), pick_less_loaded(LOADS, 2, 0));
    }
}
