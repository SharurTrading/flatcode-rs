//! Split signed UTC epoch seconds into a whole epoch day and nonnegative second-of-day.

/// Split signed UTC epoch seconds into a whole epoch day and nonnegative second-of-day.
///
/// Days are exactly 86400 seconds; leap seconds and timezones are outside this representation.
#[must_use]
pub fn split_epoch_seconds(seconds: i64) -> (i64, i64) {
    let day = seconds.div_euclid(86_400);
    let remainder = seconds.rem_euclid(86_400);
    (day, remainder)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_negative_timestamp() {
        assert_eq!(split_epoch_seconds(-1), (-1, 86_399));
    }

    #[test]
    fn splits_positive_timestamp() {
        assert_eq!(split_epoch_seconds(86_405), (1, 5));
    }
}
