//! Map a Gregorian civil date to its ISO-style week-based year, week number and weekday.

/// Map a Gregorian civil date to its ISO-style week-based year, week number and weekday.
///
/// Week one is the week containing January 4; Monday is weekday one; adjacent week-year must fit i32.
#[must_use]
pub fn gregorian_week_date(year: i32, month: u8, day: u8) -> Option<(i32, u8, u8)> {
    use crate::{
        epoch_days_gregorian_date::epoch_days_gregorian_date,
        gregorian_date_epoch_days::gregorian_date_epoch_days,
        weekday_from_epoch_days::weekday_from_epoch_days,
    };
    let days = gregorian_date_epoch_days(year, month, day)?;
    let weekday = weekday_from_epoch_days(days);
    let thursday = days.checked_add(4_i64.checked_sub(weekday)?)?;
    let (week_year, _, _) = epoch_days_gregorian_date(thursday)?;
    let january_fourth = gregorian_date_epoch_days(week_year, 1, 4)?;
    let first_monday =
        january_fourth.checked_sub(weekday_from_epoch_days(january_fourth).checked_sub(1)?)?;
    let week = days
        .checked_sub(first_monday)?
        .checked_div(7)?
        .checked_add(1)?;
    Some((
        week_year,
        u8::try_from(week).ok()?,
        u8::try_from(weekday).ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assigns_week_year_across_january_boundary() {
        assert_eq!(
            [
                gregorian_week_date(2021, 1, 1),
                gregorian_week_date(2021, 1, 4)
            ],
            [Some((2020, 53, 5)), Some((2021, 1, 1))]
        );
    }

    #[test]
    fn assigns_week_year_across_december_boundary() {
        assert_eq!(gregorian_week_date(2018, 12, 31), Some((2019, 1, 1)));
    }
}
