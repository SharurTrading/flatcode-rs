//! Compare strings with ASCII numeric runs ordered by numeric magnitude without parsing into fixed-width integers.

/// Compare strings with ASCII numeric runs ordered by numeric magnitude without parsing into fixed-width integers.
///
/// Non-digit runs compare by raw UTF-8 byte order; equal numeric values prefer shorter digit runs.
#[must_use]
pub fn natural_ascii_cmp(left: &str, right: &str) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    let (mut left, mut right) = (left.as_bytes(), right.as_bytes());
    while let (Some(&a), Some(&b)) = (left.first(), right.first()) {
        if a.is_ascii_digit() && b.is_ascii_digit() {
            let left_len = left.iter().take_while(|byte| byte.is_ascii_digit()).count();
            let right_len = right
                .iter()
                .take_while(|byte| byte.is_ascii_digit())
                .count();
            let (left_run, left_rest) = left.split_at(left_len);
            let (right_run, right_rest) = right.split_at(right_len);
            let left_zeroes = left_run.iter().take_while(|&&byte| byte == b'0').count();
            let right_zeroes = right_run.iter().take_while(|&&byte| byte == b'0').count();
            let left_value = &left_run[left_zeroes..];
            let right_value = &right_run[right_zeroes..];
            let order = left_value
                .len()
                .cmp(&right_value.len())
                .then_with(|| left_value.cmp(right_value))
                .then_with(|| left_len.cmp(&right_len));
            if order != Ordering::Equal {
                return order;
            }
            left = left_rest;
            right = right_rest;
        } else {
            let order = a.cmp(&b);
            if order != Ordering::Equal {
                return order;
            }
            left = &left[1..];
            right = &right[1..];
        }
    }
    left.len().cmp(&right.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_numeric_runs_by_magnitude() {
        assert_eq!(
            [
                natural_ascii_cmp("batch2", "batch10"),
                natural_ascii_cmp("x999999999999999999999", "x1000000000000000000000")
            ],
            [std::cmp::Ordering::Less, std::cmp::Ordering::Less]
        );
    }

    #[test]
    fn uses_shorter_numeric_run_to_break_leading_zero_ties() {
        assert_eq!(
            natural_ascii_cmp("file2", "file02"),
            std::cmp::Ordering::Less
        );
    }

    #[test]
    fn continues_comparison_after_equal_runs() {
        assert_eq!(natural_ascii_cmp("a2b", "a2a"), std::cmp::Ordering::Greater);
    }
}
