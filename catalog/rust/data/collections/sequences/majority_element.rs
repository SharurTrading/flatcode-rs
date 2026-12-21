//! Find an element occurring in strictly more than half the positions.

/// Find an element occurring in strictly more than half the positions.
///
/// Verifies the cancellation candidate before returning it.
// Cancellation count never exceeds input length and is decremented only when positive.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn majority_element<T: Eq>(values: &[T]) -> Option<&T> {
    let mut candidate = None;
    let mut count = 0_usize;
    for value in values {
        if count == 0 {
            candidate = Some(value);
            count = 1;
        } else if candidate == Some(value) {
            count += 1;
        } else {
            count -= 1;
        }
    }
    let candidate = candidate?;
    (values.iter().filter(|value| *value == candidate).count() > values.len() / 2)
        .then_some(candidate)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_strict_majority() {
        assert_eq!(majority_element(&[1, 2, 1, 1, 3]), Some(&1));
    }

    #[test]
    fn rejects_unverified_candidate_and_tie() {
        assert_eq!(
            [
                majority_element(&[1, 2, 3]),
                majority_element(&[1, 1, 2, 2])
            ],
            [None, None]
        );
    }

    #[test]
    fn matches_direct_counts_for_small_sequences() {
        for encoded in 0..81_u32 {
            let values = std::array::from_fn::<_, 4, _>(|index| {
                encoded / 3_u32.pow(u32::try_from(index).expect("small index")) % 3
            });
            let expected = values
                .iter()
                .find(|value| values.iter().filter(|other| *other == *value).count() > 2);
            assert_eq!(majority_element(&values), expected);
        }
    }
}
