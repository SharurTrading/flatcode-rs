//! Compute the length of the longest strictly increasing subsequence.

/// Compute the length of the longest strictly increasing subsequence.
///
/// Nonadjacent elements may be selected; equal values do not extend a subsequence.
#[must_use]
pub fn longest_increasing_subsequence_len<T: Ord>(values: &[T]) -> usize {
    let mut tails: Vec<&T> = Vec::new();
    for value in values {
        let index = tails.partition_point(|tail| *tail < value);
        if let Some(tail) = tails.get_mut(index) {
            *tail = value;
        } else {
            tails.push(value);
        }
    }
    tails.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_nonincreasing_elements() {
        assert_eq!(longest_increasing_subsequence_len(&[3, 1, 2, 0, 5]), 3);
    }

    #[test]
    fn duplicates_do_not_extend_sequence() {
        assert_eq!(longest_increasing_subsequence_len(&[2, 2, 2]), 1);
    }
}
