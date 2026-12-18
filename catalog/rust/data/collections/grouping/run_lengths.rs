//! Run-length encoding of adjacent equal elements.
//!
//! Encoding `[3, 3, 1, 3]` yields runs `(3, 2)`, `(1, 1)` and `(3, 1)`.

/// Lazily yields each maximal run's first element reference and its length.
///
/// Consecutive elements are compared using `Eq`. Each length is positive.
/// Runs follow input order, and equal elements separated by a different
/// element belong to distinct runs. An empty slice produces no runs.
pub fn run_lengths<T: Eq>(items: &[T]) -> impl Iterator<Item = (&T, usize)> {
    items
        .chunk_by(|left, right| left == right)
        .map(|run| (&run[0], run.len()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct Counted<'a> {
        value: u8,
        comparisons: &'a Cell<usize>,
    }

    impl PartialEq for Counted<'_> {
        fn eq(&self, other: &Self) -> bool {
            self.comparisons
                .set(self.comparisons.get().saturating_add(1));
            self.value == other.value
        }
    }

    impl Eq for Counted<'_> {}

    #[test]
    fn counts_consecutive_equal_items_and_borrows_the_first() {
        let items = [3, 3, 1, 3];
        let runs = run_lengths(&items).collect::<Vec<_>>();
        assert_eq!(runs, [(&3, 2), (&1, 1), (&3, 1)]);
        assert!(std::ptr::eq(runs[0].0, std::ptr::from_ref(&items[0])));
        assert!(std::ptr::eq(runs[2].0, std::ptr::from_ref(&items[3])));
    }

    #[test]
    fn handles_empty_singleton_identical_and_distinct_items() {
        assert_eq!(run_lengths::<u8>(&[]).next(), None);
        assert_eq!(run_lengths(&[1]).collect::<Vec<_>>(), [(&1, 1)]);
        assert_eq!(run_lengths(&[1, 1, 1]).collect::<Vec<_>>(), [(&1, 3)]);
        assert_eq!(
            run_lengths(&[1, 2, 3]).collect::<Vec<_>>(),
            [(&1, 1), (&2, 1), (&3, 1)]
        );
    }

    #[test]
    fn iterates_runs_of_owned_strings() {
        let owned = [String::from("a"), String::from("a"), String::from("b")];
        let mut runs = run_lengths(&owned);
        assert_eq!(runs.next(), Some((&owned[0], 2)));
        assert_eq!(runs.next(), Some((&owned[2], 1)));
        assert_eq!(runs.next(), None);
    }

    #[test]
    fn compares_items_only_as_runs_are_consumed() {
        let comparisons = Cell::new(0);
        let items = [1, 1, 2, 2, 3, 3].map(|value| Counted {
            value,
            comparisons: &comparisons,
        });
        let mut runs = run_lengths(&items);
        assert_eq!(comparisons.get(), 0);
        assert_eq!(
            runs.next().map(|(item, count)| (item.value, count)),
            Some((1, 2))
        );
        assert_eq!(comparisons.get(), 2);
    }
}
