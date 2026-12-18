//! Sustained threshold breaches.

use std::{num::NonZeroUsize, ops::Range};
/// Returns qualifying maximal runs, including a final run at end of input.
#[must_use]
pub fn threshold_runs<T: Ord>(
    values: &[T],
    threshold: &T,
    minimum: NonZeroUsize,
) -> Vec<Range<usize>> {
    let mut runs = Vec::new();
    let mut start = 0usize;
    for (i, value) in values.iter().enumerate() {
        if value < threshold {
            if i.saturating_sub(start) >= minimum.get() {
                runs.push(start..i);
            }
            start = i.saturating_add(1);
        }
    }
    if values.len().saturating_sub(start) >= minimum.get() {
        runs.push(start..values.len());
    }
    runs
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_only_runs_at_or_above_threshold_with_minimum_length() {
        let minimum = NonZeroUsize::new(2).expect("positive");
        assert_eq!(
            threshold_runs(&[7, 5, 1, 8, 0, 5, 6], &5, minimum),
            vec![0..2, 5..7]
        );
        assert_eq!(
            threshold_runs(&[5], &5, minimum),
            Vec::<Range<usize>>::new()
        );
    }
}
