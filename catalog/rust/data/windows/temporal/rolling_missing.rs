//! Observed and missing counts in full sliding windows.

use std::num::NonZeroUsize;
/// Returns (observed, missing) counts for each full window.
#[must_use]
pub fn rolling_missing<T>(items: &[Option<T>], width: NonZeroUsize) -> Vec<(usize, usize)> {
    let width = width.get();
    let mut observed = 0_usize;
    let mut output = Vec::new();
    for (position, item) in items.iter().enumerate() {
        if position
            .checked_sub(width)
            .and_then(|index| items.get(index))
            .is_some_and(Option::is_some)
        {
            observed = observed.saturating_sub(1);
        }
        if item.is_some() {
            observed = observed.saturating_add(1);
        }
        if position.saturating_add(1) >= width {
            output.push((observed, width.saturating_sub(observed)));
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_zero_values_as_observed() {
        assert_eq!(
            rolling_missing(
                &[Some(0), None, None, Some(3)],
                NonZeroUsize::new(2).expect("positive width")
            ),
            vec![(1, 1), (0, 2), (1, 1)]
        );
    }

    #[test]
    fn singleton_missing_is_distinct_from_observed() {
        assert_eq!(
            rolling_missing(&[None, Some(0)], NonZeroUsize::MIN),
            vec![(0, 1), (1, 0)]
        );
    }

    #[test]
    fn short_input_has_no_complete_window() {
        assert_eq!(
            rolling_missing(&[Some(1)], NonZeroUsize::new(2).expect("positive width")),
            Vec::<(usize, usize)>::new()
        );
    }
}
