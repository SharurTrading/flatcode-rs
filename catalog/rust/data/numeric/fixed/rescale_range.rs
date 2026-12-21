//! Map an integer value from an ascending bounded source range into an ascending or descending destination range.

/// Map an integer value from an ascending bounded source range into an ascending or descending destination range.
///
/// Source must be strictly increasing and value within it; output truncates the interpolated delta toward zero.
#[must_use]
pub fn rescale_range(value: i32, source: (i32, i32), destination: (i32, i32)) -> Option<i32> {
    if source.0 >= source.1 || value < source.0 || value > source.1 {
        return None;
    }
    let offset = i128::from(value).checked_sub(i128::from(source.0))?;
    let span = i128::from(destination.1).checked_sub(i128::from(destination.0))?;
    let denominator = i128::from(source.1).checked_sub(i128::from(source.0))?;
    let scaled = offset.checked_mul(span)?.checked_div(denominator)?;
    i32::try_from(i128::from(destination.0).checked_add(scaled)?).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supports_reversed_destination_mapping() {
        assert_eq!(rescale_range(25, (0, 100), (200, 0)), Some(150));
    }

    #[test]
    fn rejects_invalid_source_range() {
        assert_eq!(
            [
                rescale_range(5, (10, 0), (0, 10)),
                rescale_range(11, (0, 10), (0, 100))
            ],
            [None, None]
        );
    }
}
