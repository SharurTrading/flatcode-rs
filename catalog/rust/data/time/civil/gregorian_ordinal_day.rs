//! Convert a validated Gregorian date to its one-based day-of-year.

/// Convert a validated Gregorian date to its one-based day-of-year.
///
/// Uses proleptic Gregorian rules; year zero is valid.
// All validated day sums are at most 366.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn gregorian_ordinal_day(year: i32, month: u8, day: u8) -> Option<u16> {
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
    let index = usize::from(month.checked_sub(1)?);
    if day == 0 || u16::from(day) > *lengths.get(index)? {
        return None;
    }
    Some(lengths.get(..index)?.iter().sum::<u16>() + u16::from(day))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_leap_day() {
        assert_eq!(
            [
                gregorian_ordinal_day(2024, 3, 1),
                gregorian_ordinal_day(2023, 3, 1)
            ],
            [Some(61), Some(60)]
        );
    }

    #[test]
    fn rejects_impossible_date() {
        assert_eq!(
            [
                gregorian_ordinal_day(2023, 2, 29),
                gregorian_ordinal_day(2024, 4, 31)
            ],
            [None, None]
        );
    }
}
