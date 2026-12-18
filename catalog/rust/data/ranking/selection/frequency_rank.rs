//! Frequency ranking with deterministic input-order ties.

use std::{cmp::Reverse, collections::BTreeMap};

/// Returns one reference and an occurrence count per distinct element.
///
/// Elements that compare equal under `Ord` are counted together. The
/// reference is to the first occurrence of each distinct element. Results
/// are sorted by descending count, with ties ordered by first occurrence.
/// Empty input returns an empty result.
#[must_use]
pub fn frequency_rank<T: Ord>(items: &[T]) -> Vec<(&T, usize)> {
    let mut counts = BTreeMap::<&T, (usize, usize)>::new();
    for (index, item) in items.iter().enumerate() {
        let (count, _) = counts.entry(item).or_insert((0, index));
        *count = count.saturating_add(1);
    }
    let mut ranked: Vec<_> = counts
        .into_iter()
        .map(|(item, (count, first_index))| (item, count, first_index))
        .collect();
    ranked.sort_unstable_by_key(|&(_, count, first_index)| (Reverse(count), first_index));
    ranked
        .into_iter()
        .map(|(item, count, _)| (item, count))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_by_frequency_then_first_occurrence_and_borrows_items() {
        let items = [
            String::from("z"),
            String::from("b"),
            String::from("a"),
            String::from("b"),
            String::from("z"),
            String::from("b"),
            String::from("a"),
            String::from("c"),
        ];
        let ranked = frequency_rank(&items);
        assert_eq!(
            ranked,
            [
                (&items[1], 3),
                (&items[0], 2),
                (&items[2], 2),
                (&items[7], 1)
            ]
        );
        for ((item, _), first_index) in ranked.iter().zip([1, 0, 2, 7]) {
            assert!(std::ptr::eq(*item, std::ptr::from_ref(&items[first_index])));
        }
    }

    #[test]
    fn handles_empty_singleton_identical_and_distinct_input() {
        assert_eq!(frequency_rank(&[7, 7, 7]), [(&7, 3)]);
        assert_eq!(frequency_rank(&[3, 1, 2]), [(&3, 1), (&1, 1), (&2, 1)]);
        assert_eq!(frequency_rank(&[7]), [(&7, 1)]);
        assert_eq!(frequency_rank::<u8>(&[]), [] as [(&u8, usize); 0]);
    }
}
