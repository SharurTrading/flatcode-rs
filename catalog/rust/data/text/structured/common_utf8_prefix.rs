//! Return a shared text prefix consisting only of complete matching scalars.

/// Return a shared text prefix consisting only of complete matching scalars.
///
/// Comparison is case-sensitive and performs no Unicode normalization.
// The accumulated byte lengths describe a matching prefix and never exceed the input size.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn common_utf8_prefix<'a>(left: &'a str, right: &str) -> &'a str {
    let mut bytes = 0_usize;
    for (left, right) in left.chars().zip(right.chars()) {
        if left != right {
            break;
        }
        bytes += left.len_utf8();
    }
    &left[..bytes]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn never_splits_similar_multibyte_characters() {
        assert_eq!(common_utf8_prefix("xé", "xê"), "x");
    }

    #[test]
    fn handles_prefix_of_different_length() {
        assert_eq!(common_utf8_prefix("alpha", "alphabet"), "alpha");
    }
}
