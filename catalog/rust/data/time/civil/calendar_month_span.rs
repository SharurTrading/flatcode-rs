//! Return the half-open epoch-day range occupied by one Gregorian month.

/// Return the half-open epoch-day range occupied by one Gregorian month.
///
/// Month indexes are one through twelve; uses proleptic Gregorian dates.
#[must_use]
pub fn calendar_month_span(year: i32, month: u8) -> Option<std::ops::Range<i64>> {
    let start = crate::gregorian_date_epoch_days::gregorian_date_epoch_days(year, month, 1)?;
    let length = crate::gregorian_days_in_month::gregorian_days_in_month(year, month)?;
    Some(start..start.checked_add(i64::from(length))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_leap_february() {
        assert_eq!(
            [
                calendar_month_span(2024, 2).map(|span| span.end - span.start),
                calendar_month_span(2023, 2).map(|span| span.end - span.start)
            ],
            [Some(29), Some(28)]
        );
    }

    #[test]
    fn rejects_invalid_calendar_month() {
        assert_eq!(calendar_month_span(2024, 13), None);
    }
}
