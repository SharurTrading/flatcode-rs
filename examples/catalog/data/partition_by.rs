//! Stable partitioning by a caller-supplied predicate.
//!
//! Partitioning `[3, 2, 5, 4]` by whether elements are even gives references
//! to `[2, 4]` and `[3, 5]`, respectively.

/// Splits references into elements satisfying `predicate` and the remaining elements.
///
/// Returns the satisfying partition first. Evaluates the predicate exactly
/// once per element in input order. Both partitions preserve input order and
/// all occurrences. Empty input produces two empty partitions.
#[must_use]
pub fn partition_by<'a, T>(
    items: &'a [T],
    mut predicate: impl FnMut(&'a T) -> bool,
) -> (Vec<&'a T>, Vec<&'a T>) {
    items.iter().partition(|item| predicate(item))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let items = [3, 2, 5, 4, 2];
        let mut visited = Vec::new();
        let (matching, remaining) = partition_by(&items, |item| {
            visited.push(item);
            item % 2 == 0
        });
        assert_eq!(visited, items.iter().collect::<Vec<_>>());
        assert_eq!(matching, [&2, &4, &2]);
        assert_eq!(remaining, [&3, &5]);
        assert!(std::ptr::eq(matching[0], std::ptr::from_ref(&items[1])));
        assert!(std::ptr::eq(matching[2], std::ptr::from_ref(&items[4])));
        assert!(std::ptr::eq(remaining[1], std::ptr::from_ref(&items[2])));
        assert_eq!(
            partition_by(&items, |_| true),
            (items.iter().collect(), Vec::new())
        );
        assert_eq!(
            partition_by(&items, |_| false),
            (Vec::new(), items.iter().collect())
        );
        assert_eq!(
            partition_by::<u8>(&[], |_| panic!("empty input")),
            (Vec::new(), Vec::new())
        );
        let owned = [String::from("apple"), String::from("pear")];
        let (matching, remaining) = partition_by(&owned, |item| item.starts_with('a'));
        assert!(std::ptr::eq(matching[0], std::ptr::from_ref(&owned[0])));
        assert!(std::ptr::eq(remaining[0], std::ptr::from_ref(&owned[1])));
    }
}
