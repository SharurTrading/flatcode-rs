//! Convert one-based Gregorian day-of-year to a month and day.

/// Convert one-based Gregorian day-of-year to a month and day.
///
/// Rejects zero and ordinal dates beyond the length of the given year.
// Month length is subtracted only when the remaining ordinal is larger.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn ordinal_to_month_day(year: i32, ordinal: u16) -> Option<(u8, u8)> {
    if ordinal == 0 {
        return None;
    }
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let lengths = [
        31_u16,
        if leap { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let mut remaining = ordinal;
    for (index, length) in lengths.into_iter().enumerate() {
        if remaining <= length {
            return Some((
                u8::try_from(index).ok()?.checked_add(1)?,
                u8::try_from(remaining).ok()?,
            ));
        }
        remaining -= length;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_leap_day_and_year_end() {
        assert_eq!(
            [
                ordinal_to_month_day(2024, 60),
                ordinal_to_month_day(2024, 366)
            ],
            [Some((2, 29)), Some((12, 31))]
        );
    }

    #[test]
    fn rejects_invalid_ordinals() {
        assert_eq!(
            [
                ordinal_to_month_day(2023, 0),
                ordinal_to_month_day(2023, 366)
            ],
            [None, None]
        );
    }
}
