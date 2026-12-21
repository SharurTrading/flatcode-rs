//! Map a bounded nonempty coordinate span to the smallest integer pixel span that covers it.

/// Map a bounded nonempty coordinate span to the smallest integer pixel span that covers it.
///
/// Domain must be nonempty and contain the entire half-open span; zero-length query maps to an empty pixel range.
#[must_use]
pub fn span_to_covering_pixels(
    span: std::ops::Range<u64>,
    domain: std::ops::Range<u64>,
    pixels: u32,
) -> Option<std::ops::Range<u32>> {
    let width = domain.end.checked_sub(domain.start)?;
    if width == 0 || span.start > span.end || span.start < domain.start || span.end > domain.end {
        return None;
    }
    let start =
        u128::from(span.start.checked_sub(domain.start)?).checked_mul(u128::from(pixels))?;
    let end = u128::from(span.end.checked_sub(domain.start)?).checked_mul(u128::from(pixels))?;
    let first = u32::try_from(start.checked_div(u128::from(width))?).ok()?;
    let last = if span.start == span.end {
        first
    } else {
        u32::try_from(end.div_ceil(u128::from(width))).ok()?
    };
    Some(first..last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_fractional_pixel_boundaries() {
        assert_eq!(span_to_covering_pixels(1..4, 0..10, 7), Some(0..3));
    }

    #[test]
    fn maps_empty_span_without_extra_pixel() {
        assert_eq!(span_to_covering_pixels(1..1, 0..10, 7), Some(0..0));
    }

    #[test]
    fn rejects_span_outside_domain() {
        assert_eq!(span_to_covering_pixels(9..11, 0..10, 7), None);
    }
}
