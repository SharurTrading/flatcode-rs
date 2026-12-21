//! Interpolate an integer value between two tick-indexed endpoints using exact widened arithmetic.

/// Interpolate an integer value between two tick-indexed endpoints using exact widened arithmetic.
///
/// Ticks must be strictly ascending and query must be inclusive within them; fractions truncate toward zero in the interpolated delta.
#[must_use]
pub fn interpolate_integer_endpoints(
    start_tick: u64,
    end_tick: u64,
    query: u64,
    start_value: i32,
    end_value: i32,
) -> Option<i32> {
    let width = end_tick.checked_sub(start_tick)?;
    if width == 0 || query < start_tick || query > end_tick {
        return None;
    }
    let delta = i128::from(end_value).checked_sub(i128::from(start_value))?;
    let offset = i128::from(query.checked_sub(start_tick)?);
    let interpolated = i128::from(start_value)
        .checked_add(delta.checked_mul(offset)?.checked_div(i128::from(width))?)?;
    i32::try_from(interpolated).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interpolates_signed_values() {
        assert_eq!(interpolate_integer_endpoints(0, 4, 3, 10, -10), Some(-5));
    }

    #[test]
    fn rejects_out_of_range_or_degenerate_span() {
        assert_eq!(
            [
                interpolate_integer_endpoints(0, 4, 5, 0, 10),
                interpolate_integer_endpoints(1, 1, 1, 0, 10)
            ],
            [None, None]
        );
    }
}
