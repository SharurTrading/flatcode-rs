//! Calculate the lower median over each full observation window.

/// Calculate the lower median over each full observation window.
///
/// Even window lengths use the lower middle observation; no partial boundary windows.
// The nonzero window width makes the lower median index valid.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn moving_median_i64(samples: &[i64], window: std::num::NonZeroUsize) -> Vec<i64> {
    let width = window.get();
    samples
        .windows(width)
        .map(|window| {
            let mut ordered = window.to_vec();
            let index = (width - 1) / 2;
            let (_, median, _) = ordered.select_nth_unstable(index);
            *median
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_isolated_outlier() {
        assert_eq!(
            moving_median_i64(
                &[3, 100, 4, 5],
                std::num::NonZeroUsize::new(3).expect("positive")
            ),
            vec![4, 5]
        );
    }

    #[test]
    fn uses_lower_middle_for_even_window() {
        assert_eq!(
            moving_median_i64(
                &[9, 3, 6],
                std::num::NonZeroUsize::new(2).expect("positive")
            ),
            vec![3, 3]
        );
    }
}
