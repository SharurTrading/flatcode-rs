//! Determine the length of a proleptic Gregorian calendar month.

/// Determine the length of a proleptic Gregorian calendar month.
///
/// January is month one; Gregorian leap-year rules apply to all signed years.
#[must_use]
pub fn gregorian_days_in_month(year: i32, month: u8) -> Option<u8> {
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => Some(31),
        4 | 6 | 9 | 11 => Some(30),
        2 => Some(if leap { 29 } else { 28 }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_full_gregorian_leap_rule() {
        assert_eq!(
            [
                gregorian_days_in_month(1900, 2),
                gregorian_days_in_month(2000, 2),
                gregorian_days_in_month(2024, 2)
            ],
            [Some(28), Some(29), Some(29)]
        );
    }

    #[test]
    fn rejects_invalid_month() {
        assert_eq!(
            [
                gregorian_days_in_month(2024, 0),
                gregorian_days_in_month(2024, 13)
            ],
            [None, None]
        );
    }
}
