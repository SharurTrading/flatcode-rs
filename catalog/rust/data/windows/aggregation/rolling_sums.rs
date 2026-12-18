//! Fixed-width moving totals for unsigned samples.

use std::num::NonZeroUsize;

/// Yields each complete window's zero-based start and total in ascending start order.
///
/// The window advances by one item. No window is returned for a short input.
/// Totals above `u64::MAX` are capped independently, so later windows can
/// decrease again. The caller decides how to rank, display or filter totals.
/// For example, width two over `[2_u32, 3, 4]` yields `(0, 5)` and `(1, 7)`.
///
/// Use a consistent conversion to `u64`. A sample can be read on entry and exit.
pub fn rolling_sums<T: Copy + Into<u64>>(
    items: &[T],
    window_size: NonZeroUsize,
) -> impl Iterator<Item = (usize, u64)> {
    items
        .split_at_checked(window_size.get())
        .into_iter()
        .flat_map(|(first, remaining)| {
            // Keep the excess until it leaves the window. One u64 per slice element fits u128.
            let widen = |sample: &T| u128::from((*sample).into());
            let mut sum = first.iter().map(widen).sum::<u128>();
            let initial = sum;
            let following = items
                .iter()
                .zip(remaining)
                .map(move |(outgoing, incoming)| {
                    sum = sum
                        .saturating_sub(widen(outgoing))
                        .saturating_add(widen(incoming));
                    sum
                });
            std::iter::once(initial)
                .chain(following)
                .map(|total| u64::try_from(total).unwrap_or(u64::MAX))
                .enumerate()
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_start_index_and_sum_for_each_complete_window() {
        let width = NonZeroUsize::new(2).expect("positive fixture size");
        assert_eq!(
            rolling_sums(&[2_u32, 3, 4], width).collect::<Vec<_>>(),
            [(0, 5), (1, 7)]
        );
    }

    #[test]
    fn saturates_large_sums_and_recovers_when_large_items_leave_window() {
        let width = NonZeroUsize::new(2).expect("positive fixture size");
        let values = [u64::MAX, u64::MAX, 1, 2, 0];
        assert_eq!(
            rolling_sums(&values, width).collect::<Vec<_>>(),
            [(0, u64::MAX), (1, u64::MAX), (2, 3), (3, 2),]
        );
    }

    #[test]
    fn returns_no_windows_if_width_exceeds_input() {
        let values = [u64::MAX, u64::MAX, 1, 2, 0];
        assert_eq!(rolling_sums(&values, NonZeroUsize::MAX).next(), None);
    }

    #[test]
    fn matches_saturating_window_reference_for_sample_prefixes_and_widths() {
        let values = [u64::MAX, u64::MAX, 1, 2, 0];
        for length in 0..=values.len() {
            for width in 1..=6 {
                let samples = &values[..length];
                let expected = samples
                    .windows(width)
                    .map(|window| window.iter().copied().fold(0_u64, u64::saturating_add))
                    .enumerate();
                assert!(
                    rolling_sums(
                        samples,
                        NonZeroUsize::new(width).expect("positive fixture size")
                    )
                    .eq(expected)
                );
            }
        }
    }
}
