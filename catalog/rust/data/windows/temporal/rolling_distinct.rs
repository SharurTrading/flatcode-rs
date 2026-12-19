//! Exact distinct counts in full sliding windows.

use std::{collections::BTreeMap, num::NonZeroUsize};
/// Counts distinct values in each full window in input order.
#[must_use]
pub fn rolling_distinct<T: Ord>(items: &[T], width: NonZeroUsize) -> Vec<usize> {
    let width = width.get();
    let mut counts = BTreeMap::<&T, usize>::new();
    let mut output = Vec::new();
    for (position, item) in items.iter().enumerate() {
        if let Some(expired) = position
            .checked_sub(width)
            .and_then(|index| items.get(index))
            && let Some(count) = counts.get_mut(expired)
        {
            *count = count.saturating_sub(1);
            if *count == 0 {
                counts.remove(expired);
            }
        }
        let count = counts.entry(item).or_default();
        *count = count.saturating_add(1);
        if position.saturating_add(1) >= width {
            output.push(counts.len());
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_category_until_final_occurrence_expires() {
        assert_eq!(
            rolling_distinct(
                &["a", "a", "b", "c", "c"],
                NonZeroUsize::new(3).expect("positive width")
            ),
            vec![2, 3, 2]
        );
    }

    #[test]
    fn singleton_windows_have_one_category() {
        assert_eq!(
            rolling_distinct(&[1, 1, 2], NonZeroUsize::MIN),
            vec![1, 1, 1]
        );
    }

    #[test]
    fn short_input_has_no_full_windows() {
        assert_eq!(
            rolling_distinct(&[1], NonZeroUsize::new(2).expect("positive width")),
            Vec::<usize>::new()
        );
    }

    #[test]
    fn matches_direct_distinct_counts_for_small_binary_windows() {
        for mask in 0_u8..32 {
            let values: Vec<_> = (0..5).map(|bit| mask & (1 << bit) != 0).collect();
            for width in 1..=6 {
                let expected: Vec<_> = values
                    .windows(width)
                    .map(|window| {
                        window
                            .iter()
                            .collect::<std::collections::BTreeSet<_>>()
                            .len()
                    })
                    .collect();
                assert_eq!(
                    rolling_distinct(&values, NonZeroUsize::new(width).expect("positive width")),
                    expected
                );
            }
        }
    }
}
