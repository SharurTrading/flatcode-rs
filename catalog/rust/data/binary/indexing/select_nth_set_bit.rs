//! Locate the zero-based bit position of the requested zero-based set-bit rank.

/// Locate the zero-based bit position of the requested zero-based set-bit rank.
///
/// Bits are ordered from low to high within each word, then in word input order.
#[must_use]
pub fn select_nth_set_bit(words: &[u64], mut rank: usize) -> Option<usize> {
    for (index, &word) in words.iter().enumerate() {
        let count = usize::try_from(word.count_ones()).ok()?;
        if rank >= count {
            rank = rank.checked_sub(count)?;
            continue;
        }
        let mut bits = word;
        for _ in 0..rank {
            bits &= bits.checked_sub(1)?;
        }
        return index
            .checked_mul(64)?
            .checked_add(usize::try_from(bits.trailing_zeros()).ok()?);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locates_rank_across_word_boundary() {
        assert_eq!(select_nth_set_bit(&[0b1001, 0b1010], 2), Some(65));
    }

    #[test]
    fn rejects_rank_at_or_beyond_cardinality() {
        assert_eq!(select_nth_set_bit(&[0b1001], 2), None);
    }
}
