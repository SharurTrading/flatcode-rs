//! Shift a calendar month by a signed number of months across year boundaries.

/// Shift a calendar month by a signed number of months across year boundaries.
///
/// Month numbers are one through twelve; returns None when the destination year exceeds i32.
// The widened i32 year and i64 delta fit i128; calendar division uses twelve.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn month_offset(year: i32, month: u8, delta: i64) -> Option<(i32, u8)> {
    if !(1..=12).contains(&month) {
        return None;
    }
    let index = i128::from(year) * 12 + i128::from(month) - 1 + i128::from(delta);
    Some((
        i32::try_from(index.div_euclid(12)).ok()?,
        u8::try_from(index.rem_euclid(12) + 1).ok()?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crosses_year_boundary_backward() {
        assert_eq!(month_offset(2024, 1, -2), Some((2023, 11)));
    }

    #[test]
    fn rejects_unrepresentable_year_and_invalid_month() {
        assert_eq!(
            [month_offset(i32::MAX, 12, 1), month_offset(2024, 13, 0)],
            [None, None]
        );
    }
}
