//! Count a particular weekday in a contiguous calendar day span.

/// Count a particular weekday in a contiguous calendar day span.
///
/// Weekday numbers are one through seven; the first day is included in the span.
// Weekday difference fits i16, the modulus is fixed, and the count is at most days.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn weekday_occurrences_in_span(
    first_weekday: u8,
    days: u64,
    chosen_weekday: u8,
) -> Option<u64> {
    if !(1..=7).contains(&first_weekday) || !(1..=7).contains(&chosen_weekday) {
        return None;
    }
    let delta = (i16::from(chosen_weekday) - i16::from(first_weekday)).rem_euclid(7);
    let extra = u64::try_from(delta).ok()? < days % 7;
    Some(days / 7 + u64::from(extra))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accounts_for_remainder_days() {
        assert_eq!(
            [
                weekday_occurrences_in_span(5, 10, 5),
                weekday_occurrences_in_span(5, 10, 1)
            ],
            [Some(2), Some(1)]
        );
    }

    #[test]
    fn rejects_invalid_weekday() {
        assert_eq!(weekday_occurrences_in_span(0, 10, 1), None);
    }
}
