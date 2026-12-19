//! Sustained threshold breaches and consecutive indexed observations.
//!
//! ```rust
//! use app_components::threshold_runs::threshold_runs;
//! let samples = [(10, 6), (11, 8), (13, 7), (14, 9)];
//! let minimum = std::num::NonZeroU64::new(2).ok_or("minimum must be positive")?;
//! let runs = app_components::threshold_runs::consecutive_runs(&samples, minimum, |&(index, level)| {
//!     (level >= 5).then_some(index)
//! });
//! assert_eq!(runs, [&samples[..2], &samples[2..]]);
//! let dense_minimum = std::num::NonZeroUsize::new(2).ok_or("minimum must be positive")?;
//! let dense = threshold_runs(&[6, 8, 7, 9], &5, dense_minimum);
//! assert_eq!(dense.len(), 1);
//! assert_eq!(dense[0], 0..4);
//! Ok::<(), &str>(())
//! ```

use std::{
    num::{NonZeroU64, NonZeroUsize},
    ops::Range,
};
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

/// Returns maximal input subslices of at least `minimum` consecutive eligible items.
///
/// The projection runs once per item in input order. `None` breaks a run.
/// Each accepted index must be exactly one more than its predecessor to
/// continue a run, without wrapping at `u64::MAX`. The minimum counts items.
/// Runs retain the original records and their order. Work is linear in the
/// number of input items, independent of the distance between indices.
#[must_use]
pub fn consecutive_runs<T>(
    items: &[T],
    minimum: NonZeroU64,
    index_if_eligible: impl FnMut(&T) -> Option<u64>,
) -> Vec<&[T]> {
    // A minimum outside usize cannot be met by a slice.
    let minimum_items = usize::try_from(minimum.get()).ok();
    let mut runs = Vec::new();
    let mut run_start = None;
    let mut next_index = None;
    let observations = items.iter().map(index_if_eligible).enumerate();
    // Treat the end of input as a break to close the final run.
    for (position, index) in observations.chain(std::iter::once((items.len(), None))) {
        if index.is_none() || index != next_index {
            if let Some(start_position) = run_start {
                let run = &items[start_position..position];
                if minimum_items.is_some_and(|minimum| run.len() >= minimum) {
                    runs.push(run);
                }
            }
            run_start = index.map(|_| position);
        }
        next_index = index.and_then(|index| index.checked_add(1));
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

    #[test]
    fn retains_maximal_eligible_runs_and_splits_missing_indices() {
        let samples = [(1, 5), (2, 6), (3, 7), (5, 8), (6, 4), (7, 6), (8, 9)];
        let minimum = NonZeroU64::new(2).expect("positive minimum");
        let runs = consecutive_runs(&samples, minimum, |&(index, level)| {
            (level >= 5).then_some(index)
        });
        assert_eq!(runs, [&samples[..3], &samples[5..]]);
    }

    #[test]
    fn repeated_and_backward_indices_start_new_runs() {
        let indices = [2, 3, 3, 4, 1, 2];
        let minimum = NonZeroU64::new(2).expect("positive minimum");
        assert_eq!(
            consecutive_runs(&indices, minimum, |&index| Some(index)),
            [&indices[..2], &indices[2..4], &indices[4..]]
        );
    }

    #[test]
    fn extreme_indices_are_consecutive_only_without_wrapping() {
        let indices = [0, 1, u64::MAX - 1, u64::MAX, u64::MAX, 0, 1];
        let minimum = NonZeroU64::new(2).expect("positive minimum");
        assert_eq!(
            consecutive_runs(&indices, minimum, |&index| Some(index)),
            [&indices[..2], &indices[2..4], &indices[5..]]
        );
    }

    #[test]
    fn projects_every_original_item_exactly_once_in_order() {
        let samples = ["first", "skipped", "last"];
        let mut seen = Vec::new();
        let runs = consecutive_runs(&samples, NonZeroU64::MIN, |&sample| {
            seen.push(sample);
            (sample != "skipped").then_some(12)
        });
        assert_eq!(seen, samples);
        let expected = [&samples[..1], &samples[2..]];
        assert_eq!(runs, expected);
        assert!(std::ptr::eq(runs[0], expected[0]));
        assert!(std::ptr::eq(runs[1], expected[1]));
    }

    #[test]
    fn empty_and_ineligible_inputs_have_no_runs() {
        assert_eq!(
            consecutive_runs::<u64>(&[], NonZeroU64::MIN, |&index| Some(index)),
            Vec::<&[u64]>::new()
        );
        assert_eq!(
            consecutive_runs(&[1, 2], NonZeroU64::MIN, |_| None),
            Vec::<&[u64]>::new()
        );
    }

    #[test]
    fn maximum_minimum_excludes_short_runs_but_still_projects_every_item() {
        let indices = [0, 1, 2];
        let mut seen = Vec::new();
        let runs = consecutive_runs(&indices, NonZeroU64::MAX, |&index| {
            seen.push(index);
            Some(index)
        });
        assert_eq!(runs, Vec::<&[u64]>::new());
        assert_eq!(seen, indices);
    }

    fn is_consecutive(indices: &[Option<u64>]) -> bool {
        indices.iter().all(Option::is_some)
            && indices.windows(2).all(|pair| {
                matches!(pair, [Some(left), Some(right)] if right.checked_sub(*left) == Some(1))
            })
    }

    fn maximal_runs_oracle(items: &[Option<u64>], minimum: NonZeroU64) -> Vec<&[Option<u64>]> {
        let mut runs = Vec::new();
        for start in 0..items.len() {
            for end in start.saturating_add(1)..=items.len() {
                let run = &items[start..end];
                let size = u64::try_from(run.len()).expect("small fixture length");
                let extends_left =
                    start > 0 && is_consecutive(&items[start.saturating_sub(1)..end]);
                let extends_right =
                    end < items.len() && is_consecutive(&items[start..end.saturating_add(1)]);
                if size >= minimum.get() && is_consecutive(run) && !extends_left && !extends_right {
                    runs.push(run);
                }
            }
        }
        runs
    }

    #[test]
    fn matches_every_maximal_consecutive_subslice_of_small_inputs() {
        let indices = [
            None,
            Some(0),
            Some(1),
            Some(2),
            Some(u64::MAX - 1),
            Some(u64::MAX),
        ];
        for first in indices {
            for second in indices {
                for third in indices {
                    let items = [first, second, third];
                    for minimum in 1..=4 {
                        let minimum = NonZeroU64::new(minimum).expect("positive minimum");
                        assert_eq!(
                            consecutive_runs(&items, minimum, |&index| index),
                            maximal_runs_oracle(&items, minimum),
                            "items {items:?}, minimum {minimum}"
                        );
                    }
                }
            }
        }
    }
}
