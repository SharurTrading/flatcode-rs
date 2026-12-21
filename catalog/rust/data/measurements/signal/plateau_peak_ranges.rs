//! Locate maximal flat plateaus strictly higher than the preceding and following samples.

/// Locate maximal flat plateaus strictly higher than the preceding and following samples.
///
/// Single-point peaks are included; boundary plateaus are excluded.
// Run ends are bounded by the input length and previous index is guarded.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn plateau_peak_ranges(samples: &[i64]) -> Vec<std::ops::Range<usize>> {
    let mut peaks = Vec::new();
    let mut start = 0;
    while start < samples.len() {
        let len = samples[start..]
            .iter()
            .take_while(|&&value| value == samples[start])
            .count();
        let end = start + len;
        if start > 0
            && end < samples.len()
            && samples[start] > samples[start - 1]
            && samples[start] > samples[end]
        {
            peaks.push(start..end);
        }
        start = end;
    }
    peaks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_complete_flat_peak() {
        assert_eq!(
            plateau_peak_ranges(&[1, 3, 3, 3, 2, 4, 1]),
            vec![1..4, 5..6]
        );
    }

    #[test]
    fn excludes_boundary_plateaus() {
        assert_eq!(plateau_peak_ranges(&[4, 4, 1, 3, 3]), vec![]);
    }
}
