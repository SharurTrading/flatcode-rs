//! Count concordant, discordant and tied observation pairs across two paired sequences.

/// Count concordant, discordant and tied observation pairs across two paired sequences.
///
/// Equal values in either sequence produce tied pairs; samples must have equal lengths.
// Pair count is at most n choose two and the second-index range stays within the slice.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn concordant_pair_counts(left: &[i64], right: &[i64]) -> Option<(u128, u128, u128)> {
    if left.len() != right.len() {
        return None;
    }
    let (mut same, mut opposite, mut tied) = (0, 0, 0);
    for first in 0..left.len() {
        for second in first + 1..left.len() {
            let a = left[first].cmp(&left[second]);
            let b = right[first].cmp(&right[second]);
            if a.is_eq() || b.is_eq() {
                tied += 1;
            } else if a == b {
                same += 1;
            } else {
                opposite += 1;
            }
        }
    }
    Some((same, opposite, tied))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_all_pairs() {
        assert_eq!(
            concordant_pair_counts(&[1, 2, 2], &[3, 1, 4]),
            Some((1, 1, 1))
        );
    }

    #[test]
    fn rejects_unpaired_sample() {
        assert_eq!(concordant_pair_counts(&[1, 2], &[1]), None);
    }
}
