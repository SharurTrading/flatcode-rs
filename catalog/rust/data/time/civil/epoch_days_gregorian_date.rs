//! Convert signed days relative to 1970-01-01 to a proleptic Gregorian civil date.

/// Convert signed days relative to 1970-01-01 to a proleptic Gregorian civil date.
///
/// Year uses astronomical numbering; returns None if the civil year cannot fit i32.
// Widened i64 epoch days fit i128, and era calculations use bounded positive modular remainders.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn epoch_days_gregorian_date(days: i64) -> Option<(i32, u8, u8)> {
    let shifted = i128::from(days) + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year + i128::from(month <= 2);
    Some((
        i32::try_from(year).ok()?,
        u8::try_from(month).ok()?,
        u8::try_from(day).ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_epoch_and_leap_day() {
        assert_eq!(
            [
                epoch_days_gregorian_date(-1),
                epoch_days_gregorian_date(0),
                epoch_days_gregorian_date(11_016)
            ],
            [
                Some((1969, 12, 31)),
                Some((1970, 1, 1)),
                Some((2000, 2, 29))
            ]
        );
    }

    #[test]
    fn rejects_dates_outside_year_range() {
        assert_eq!(
            [
                epoch_days_gregorian_date(i64::MIN),
                epoch_days_gregorian_date(i64::MAX)
            ],
            [None, None]
        );
    }
}
