//! Count set bits before an exclusive bit position in a packed least-significant-bit-first word sequence.

/// Count set bits before an exclusive bit position in a packed least-significant-bit-first word sequence.
///
/// End must be within available bits; padding is included if caller declares it in end.
// Word division and remainder use a fixed nonzero divisor; partial-word shift is in 1..64.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn rank_bits_prefix(words: &[u64], end: usize) -> Option<usize> {
    let complete = end / 64;
    let tail = end % 64;
    if complete > words.len() || (complete == words.len() && tail != 0) {
        return None;
    }
    let mut rank = 0_usize;
    for word in words.get(..complete)? {
        rank = rank.checked_add(usize::try_from(word.count_ones()).ok()?)?;
    }
    if tail != 0 {
        let mask = (1_u64 << tail).checked_sub(1)?;
        rank =
            rank.checked_add(usize::try_from((words.get(complete)? & mask).count_ones()).ok()?)?;
    }
    Some(rank)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_complete_words_and_partial_tail() {
        assert_eq!(rank_bits_prefix(&[u64::MAX, 0b1011], 67), Some(66));
    }

    #[test]
    fn rejects_boundary_beyond_available_words() {
        assert_eq!(rank_bits_prefix(&[1], 65), None);
    }
}
