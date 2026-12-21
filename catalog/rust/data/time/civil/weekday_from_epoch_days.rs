//! Compute ISO-style weekday number from signed UTC epoch days.

/// Compute ISO-style weekday number from signed UTC epoch days.
///
/// Day zero is Thursday 1970-01-01; Monday is one, Sunday seven; no timezone conversion.
// Euclidean remainder normalizes the day to 0..7 before applying the bounded weekday offset.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn weekday_from_epoch_days(days: i64) -> i64 {
    let zero_based = (days.rem_euclid(7) + 3).rem_euclid(7);
    zero_based + 1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_before_and_after_epoch() {
        assert_eq!(
            [
                weekday_from_epoch_days(-4),
                weekday_from_epoch_days(0),
                weekday_from_epoch_days(3)
            ],
            [7, 4, 7]
        );
    }

    #[test]
    fn handles_large_signed_day() {
        assert_eq!(weekday_from_epoch_days(i64::MAX), 4);
    }
}
