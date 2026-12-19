//! Full-window extrema using monotone candidate queues.

use std::{collections::VecDeque, num::NonZeroUsize};
/// Returns minimum and maximum for each full sliding window.
#[must_use]
pub fn rolling_extrema<T: Ord>(items: &[T], width: NonZeroUsize) -> Vec<(&T, &T)> {
    let width = width.get();
    let mut minima: VecDeque<(usize, &T)> = VecDeque::new();
    let mut maxima: VecDeque<(usize, &T)> = VecDeque::new();
    let mut output = Vec::new();
    for (position, item) in items.iter().enumerate() {
        let start = position.saturating_add(1).saturating_sub(width);
        while minima.front().is_some_and(|(index, _)| *index < start) {
            minima.pop_front();
        }
        while maxima.front().is_some_and(|(index, _)| *index < start) {
            maxima.pop_front();
        }
        while minima.back().is_some_and(|(_, value)| *value > item) {
            minima.pop_back();
        }
        while maxima.back().is_some_and(|(_, value)| *value < item) {
            maxima.pop_back();
        }
        minima.push_back((position, item));
        maxima.push_back((position, item));
        if position.saturating_add(1) >= width
            && let (Some((_, minimum)), Some((_, maximum))) = (minima.front(), maxima.front())
        {
            output.push((*minimum, *maximum));
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extrema_update_when_candidates_expire() {
        assert_eq!(
            rolling_extrema(
                &[5, 1, 4, 4, 2],
                NonZeroUsize::new(3).expect("positive width")
            ),
            vec![(&1, &5), (&1, &4), (&2, &4)]
        );
    }

    #[test]
    fn width_one_preserves_values() {
        assert_eq!(
            rolling_extrema(&[1, 2], NonZeroUsize::MIN),
            vec![(&1, &1), (&2, &2)]
        );
    }

    #[test]
    fn short_input_has_no_full_windows() {
        assert_eq!(
            rolling_extrema(&[1], NonZeroUsize::new(2).expect("positive width")),
            Vec::<(&i32, &i32)>::new()
        );
    }

    #[test]
    fn matches_direct_extrema_for_all_small_binary_windows() {
        for mask in 0_u8..32 {
            let values: Vec<_> = (0..5).map(|bit| mask & (1 << bit) != 0).collect();
            for width in 1..=6 {
                let expected: Vec<_> = values
                    .windows(width)
                    .map(|window| {
                        (
                            window.iter().min().expect("nonempty window"),
                            window.iter().max().expect("nonempty window"),
                        )
                    })
                    .collect();
                assert_eq!(
                    rolling_extrema(&values, NonZeroUsize::new(width).expect("positive width")),
                    expected
                );
            }
        }
    }
}
