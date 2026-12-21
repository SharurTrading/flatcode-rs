//! Return a shared text suffix consisting only of complete matching scalars.

/// Return a shared text suffix consisting only of complete matching scalars.
///
/// Comparison is exact and case-sensitive without normalization.
// The accumulated byte lengths describe a matching suffix and never exceed the input size.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn common_utf8_suffix<'a>(left: &'a str, right: &str) -> &'a str {
    let mut bytes = 0_usize;
    for (left, right) in left.chars().rev().zip(right.chars().rev()) {
        if left != right {
            break;
        }
        bytes += left.len_utf8();
    }
    &left[left.len() - bytes..]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_whole_multibyte_suffix() {
        assert_eq!(common_utf8_suffix("ab日", "cd日"), "日");
    }

    #[test]
    fn handles_distinct_single_scalars() {
        assert_eq!(common_utf8_suffix("é", "ê"), "");
    }
}
