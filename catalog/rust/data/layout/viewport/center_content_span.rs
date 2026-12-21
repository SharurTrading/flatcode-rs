//! Center a smaller integer-width content span within a container.

/// Center a smaller integer-width content span within a container.
///
/// Odd leftover units place the extra unit on the trailing side; content larger than the container is rejected.
#[must_use]
pub fn center_content_span(container: u64, content: u64) -> Option<std::ops::Range<u64>> {
    let free = container.checked_sub(content)?;
    let start = free / 2;
    Some(start..start.checked_add(content)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allocates_odd_padding_to_trailing_side() {
        assert_eq!(center_content_span(10, 3), Some(3..6));
    }

    #[test]
    fn rejects_oversized_content() {
        assert_eq!(center_content_span(2, 3), None);
    }
}
