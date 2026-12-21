//! Compute the distance between lower-median hinges of the sorted halves.

/// Compute the distance between lower-median hinges of the sorted halves.
///
/// For odd lengths excludes the middle observation; requires at least two observations.
// Samples have at least two elements, so both lower-median indexes are valid.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn interquartile_range(values: &[i64]) -> Option<u64> {
    if values.len() < 2 {
        return None;
    }
    let mut sorted = values.to_vec();
    sorted.sort_unstable();
    let lower = sorted.get((sorted.len() / 2 - 1) / 2)?;
    let upper = sorted.get(sorted.len().div_ceil(2) + (sorted.len() / 2 - 1) / 2)?;
    Some(lower.abs_diff(*upper))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn excludes_center_from_odd_sample_halves() {
        assert_eq!(interquartile_range(&[1, 2, 9, 10, 100]), Some(9));
    }

    #[test]
    fn handles_extreme_spread() {
        assert_eq!(interquartile_range(&[i64::MIN, i64::MAX]), Some(u64::MAX));
    }
}
