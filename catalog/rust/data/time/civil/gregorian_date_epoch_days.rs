//! Convert a valid proleptic Gregorian calendar date into signed days relative to 1970-01-01.

/// Convert a valid proleptic Gregorian calendar date into signed days relative to 1970-01-01.
///
/// Uses Gregorian civil dates with astronomical year numbering and no timezone.
// The calendar transform uses i64 for i32 years; all era and day products fit the widened range.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn gregorian_date_epoch_days(year: i32, month: u8, day: u8) -> Option<i64> {
    let month_length = crate::gregorian_days_in_month::gregorian_days_in_month(year, month)?;
    if day == 0 || day > month_length {
        return None;
    }
    let shifted_year = i64::from(year) - i64::from(month <= 2);
    let era = shifted_year.div_euclid(400);
    let year_of_era = shifted_year.rem_euclid(400);
    let shifted_month = if month > 2 {
        i64::from(month) - 3
    } else {
        i64::from(month) + 9
    };
    let day_of_year = (153 * shifted_month + 2) / 5 + i64::from(day) - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    Some(era * 146_097 + day_of_era - 719_468)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_epoch_and_prior_day() {
        assert_eq!(
            [
                gregorian_date_epoch_days(1970, 1, 1),
                gregorian_date_epoch_days(1969, 12, 31)
            ],
            [Some(0), Some(-1)]
        );
    }

    #[test]
    fn recognizes_leap_day_offsets() {
        assert_eq!(
            [
                gregorian_date_epoch_days(2000, 2, 29),
                gregorian_date_epoch_days(1900, 2, 29)
            ],
            [Some(11_016), None]
        );
    }
}
