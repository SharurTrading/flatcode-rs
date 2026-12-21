//! Find the day-of-month for the nth occurrence of a weekday.

/// Find the day-of-month for the nth occurrence of a weekday.
///
/// Caller supplies the first weekday and a month length from 28 through 31; days and occurrences
/// are one-based, and weekdays range from 1 through 7.
// Validated weekdays and the u8 occurrence bound the calculation within i16.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn weekday_nth_in_month(
    first_weekday: u8,
    month_days: u8,
    wanted_weekday: u8,
    occurrence: u8,
) -> Option<u8> {
    if !(1..=7).contains(&first_weekday)
        || !(1..=7).contains(&wanted_weekday)
        || !(28..=31).contains(&month_days)
        || occurrence == 0
    {
        return None;
    }
    let offset = (i16::from(wanted_weekday) - i16::from(first_weekday)).rem_euclid(7);
    let day = 1 + offset + 7 * (i16::from(occurrence) - 1);
    (day <= i16::from(month_days))
        .then(|| u8::try_from(day).ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locates_nth_weekday() {
        assert_eq!(weekday_nth_in_month(4, 31, 1, 3), Some(19));
    }

    #[test]
    fn rejects_nonexistent_occurrence() {
        assert_eq!(weekday_nth_in_month(1, 28, 1, 5), None);
    }
}
