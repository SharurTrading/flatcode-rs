//! Maximum fixed-width moving total for unsigned readings.

use std::num::NonZeroUsize;

/// Returns the start and saturated total of the highest-total full window.
///
/// Each complete window has `width` consecutive readings. Its total is capped
/// at `u64::MAX`, and the earliest window wins ties after capping.
/// If the width exceeds the input length, returns `None`.
/// Readings must convert consistently to `u64`.
///
/// Uses a rolling total in linear time and constant extra space.
#[must_use]
pub fn peak_window<T: Copy + Into<u64>>(items: &[T], width: NonZeroUsize) -> Option<(usize, u64)> {
    let (first, remaining) = items.split_at_checked(width.get())?;
    let widen = |sample: &T| u128::from((*sample).into());
    // A sum of one u64 per slice element fits u128, retaining excess until it leaves.
    let mut sum = first.iter().map(widen).sum::<u128>();
    let mut best = (0, u64::try_from(sum).unwrap_or(u64::MAX));
    for (offset, (outgoing, incoming)) in items.iter().zip(remaining).enumerate() {
        sum = sum
            .saturating_sub(widen(outgoing))
            .saturating_add(widen(incoming));
        let total = u64::try_from(sum).unwrap_or(u64::MAX);
        if total > best.1 {
            best = (offset.saturating_add(1), total);
        }
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_largest_window_sum_and_first_window_on_ties() {
        let width = NonZeroUsize::new(2).expect("positive fixture size");
        assert_eq!(peak_window(&[5_u32, 1, 10, 25, 2], width), Some((2, 35)));
        assert_eq!(peak_window(&[2_u32, 3, 2, 3], width), Some((0, 5)));
        assert_eq!(peak_window(&[0_u8, 0, 0], width), Some((0, 0)));
        assert_eq!(peak_window(&[1_u16], NonZeroUsize::MIN), Some((0, 1)));
        assert_eq!(peak_window(&[2_u16, 3], width), Some((0, 5)));
    }

    #[test]
    fn returns_none_if_no_complete_window_fits() {
        let width = NonZeroUsize::new(2).expect("positive fixture size");
        assert_eq!(peak_window(&[1_u16], width), None);
        assert_eq!(peak_window(&[] as &[u64], width), None);
        assert_eq!(peak_window(&[1_u64], NonZeroUsize::MAX), None);
    }

    #[test]
    fn saturates_sum_and_keeps_first_peak_on_saturated_ties() {
        let width = NonZeroUsize::new(2).expect("positive fixture size");
        assert_eq!(
            peak_window(&[1, 2, u64::MAX, u64::MAX], width),
            Some((1, u64::MAX))
        );
        assert_eq!(
            peak_window(&[0, u64::MAX, u64::MAX], width),
            Some((0, u64::MAX))
        );
    }

    #[test]
    fn matches_saturating_window_reference_for_sample_prefixes_and_widths() {
        for values in [
            [1, 3, 1, 0, 9, 7],
            [u64::MAX, u64::MAX, 1, 2, 0, 3],
            [1, 2, 3, u64::MAX, u64::MAX, 0],
        ] {
            for length in 0..=values.len() {
                for width in 1..=7 {
                    let samples = &values[..length];
                    let expected = samples
                        .windows(width)
                        .map(|window| window.iter().copied().fold(0_u64, u64::saturating_add))
                        .enumerate()
                        .reduce(|best, candidate| {
                            if candidate.1 > best.1 {
                                candidate
                            } else {
                                best
                            }
                        });
                    assert_eq!(
                        peak_window(
                            samples,
                            NonZeroUsize::new(width).expect("positive fixture size")
                        ),
                        expected
                    );
                }
            }
        }
    }
}
