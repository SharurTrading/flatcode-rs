//! Recover the permutation at a zero-based lexicographic rank.

/// Recover the permutation at a zero-based lexicographic rank.
///
/// Supports sizes up to 20; ranks outside the size factorial are invalid.
#[must_use]
pub fn permutation_from_rank(size: usize, mut rank: u64) -> Option<Vec<usize>> {
    if size > 20 {
        return None;
    }
    let mut factorials = vec![1_u64];
    for index in 1..=size {
        factorials.push(factorials.last()?.checked_mul(u64::try_from(index).ok()?)?);
    }
    if rank >= *factorials.get(size)? {
        return None;
    }
    let mut available: Vec<_> = (0..size).collect();
    let mut result = Vec::with_capacity(size);
    for slots in (0..size).rev() {
        let factor = *factorials.get(slots)?;
        let digit = usize::try_from(rank.checked_div(factor)?).ok()?;
        if digit >= available.len() {
            return None;
        }
        result.push(available.remove(digit));
        rank = rank.checked_rem(factor)?;
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_known_rank() {
        assert_eq!(permutation_from_rank(3, 4), Some(vec![2, 0, 1]));
    }

    #[test]
    fn rejects_rank_outside_factorial() {
        assert_eq!(permutation_from_rank(3, 6), None);
    }

    #[test]
    fn handles_empty_permutation() {
        assert_eq!(
            [permutation_from_rank(0, 0), permutation_from_rank(0, 1)],
            [Some(vec![]), None]
        );
    }
}
