//! Locate strict interior local maxima and minima.

/// Locate strict interior local maxima and minima.
///
/// Returns `(index, is_maximum)`; equal adjacent values cannot form strict extrema.
// Window indexes have two following elements, so index plus one remains valid.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn strict_local_extrema(samples: &[i64]) -> Vec<(usize, bool)> {
    samples
        .windows(3)
        .enumerate()
        .filter_map(|(index, window)| {
            let peak = window[1] > window[0] && window[1] > window[2];
            let trough = window[1] < window[0] && window[1] < window[2];
            (peak || trough).then_some((index + 1, peak))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_peaks_and_troughs() {
        assert_eq!(
            strict_local_extrema(&[1, 5, 2, 6, 3]),
            vec![(1, true), (2, false), (3, true)]
        );
    }

    #[test]
    fn rejects_plateau_as_strict_extremum() {
        assert_eq!(strict_local_extrema(&[1, 5, 5, 1]), vec![]);
    }
}
