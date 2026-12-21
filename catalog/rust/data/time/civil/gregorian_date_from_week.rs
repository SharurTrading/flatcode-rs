//! Convert a validated ISO-style week date into a Gregorian civil date.

/// Convert a validated ISO-style week date into a Gregorian civil date.
///
/// Week numbers are one through 53, weekday Monday is one, and nonexistent week 53 is rejected.
/// The civil result year must fit `i32`.
#[must_use]
pub fn gregorian_date_from_week(week_year: i32, week: u8, weekday: u8) -> Option<(i32, u8, u8)> {
    use crate::{
        epoch_days_gregorian_date::epoch_days_gregorian_date,
        gregorian_date_epoch_days::gregorian_date_epoch_days,
        gregorian_week_date::gregorian_week_date, weekday_from_epoch_days::weekday_from_epoch_days,
    };
    if !(1..=53).contains(&week) || !(1..=7).contains(&weekday) {
        return None;
    }
    let january_fourth = gregorian_date_epoch_days(week_year, 1, 4)?;
    let first_monday =
        january_fourth.checked_sub(weekday_from_epoch_days(january_fourth).checked_sub(1)?)?;
    let days = first_monday
        .checked_add(i64::from(week.checked_sub(1)?).checked_mul(7)?)?
        .checked_add(i64::from(weekday.checked_sub(1)?))?;
    let (year, month, day) = epoch_days_gregorian_date(days)?;
    (gregorian_week_date(year, month, day) == Some((week_year, week, weekday)))
        .then_some((year, month, day))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_valid_week_crossing_calendar_year() {
        assert_eq!(gregorian_date_from_week(2020, 53, 5), Some((2021, 1, 1)));
    }

    #[test]
    fn rejects_invalid_week_53() {
        assert_eq!(gregorian_date_from_week(2021, 53, 1), None);
    }
}
