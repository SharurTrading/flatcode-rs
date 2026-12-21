//! Reconstruct cumulative unsigned values from an initial value and nonnegative deltas.

/// Reconstruct cumulative unsigned values from an initial value and nonnegative deltas.
///
/// All reconstructed values must fit u64; empty deltas yield only the initial value.
#[must_use]
pub fn decode_unsigned_deltas(first: u64, deltas: &[u64]) -> Option<Vec<u64>> {
    let mut current = first;
    let mut decoded = vec![first];
    for &delta in deltas {
        current = current.checked_add(delta)?;
        decoded.push(current);
    }
    Some(decoded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_repeated_and_increasing_values() {
        assert_eq!(
            decode_unsigned_deltas(4, &[3, 0, 8]),
            Some(vec![4, 7, 7, 15])
        );
    }

    #[test]
    fn rejects_overflow() {
        assert_eq!(decode_unsigned_deltas(u64::MAX, &[1]), None);
    }
}
