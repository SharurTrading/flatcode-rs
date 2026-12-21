//! Find the smallest number of groups permitting an exact split into group quantities within inclusive size bounds.

/// The supplied minimum group size exceeds the maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvertedBatchBounds;

/// Find the smallest number of groups permitting an exact split into group quantities within inclusive size bounds.
///
/// Groups may vary within bounds; amount zero uses zero groups. Impossible splits produce `Ok(None)`.
///
/// # Errors
/// Reports inverted minimum and maximum group sizes.
pub fn minimum_feasible_batch_count(
    amount: u64,
    minimum: std::num::NonZeroU64,
    maximum: std::num::NonZeroU64,
) -> Result<Option<u64>, InvertedBatchBounds> {
    let (minimum, maximum) = (minimum.get(), maximum.get());
    if minimum > maximum {
        return Err(InvertedBatchBounds);
    }
    let groups = amount.div_ceil(maximum);
    Ok(groups
        .checked_mul(minimum)
        .filter(|&smallest_total| smallest_total <= amount)
        .map(|_| groups))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_inverted_bounds_from_impossible_split() {
        let two = std::num::NonZeroU64::new(2).expect("positive");
        assert_eq!(
            minimum_feasible_batch_count(0, two, std::num::NonZeroU64::MIN),
            Err(InvertedBatchBounds)
        );
        assert_eq!(minimum_feasible_batch_count(0, two, two), Ok(Some(0)));
        assert_eq!(minimum_feasible_batch_count(u64::MAX, two, two), Ok(None));
    }

    #[test]
    fn finds_minimal_feasible_group_count() {
        assert_eq!(
            minimum_feasible_batch_count(
                17,
                std::num::NonZeroU64::new(3).expect("positive"),
                std::num::NonZeroU64::new(8).expect("positive")
            ),
            Ok(Some(3))
        );
    }

    #[test]
    fn rejects_gaps_between_possible_group_totals() {
        assert_eq!(
            minimum_feasible_batch_count(
                9,
                std::num::NonZeroU64::new(5).expect("positive"),
                std::num::NonZeroU64::new(8).expect("positive")
            ),
            Ok(None)
        );
    }
}
