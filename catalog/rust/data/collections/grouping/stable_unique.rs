//! Stable deduplication of borrowed collections.

use std::collections::BTreeSet;

/// Returns references to the first occurrence of each distinct element.
///
/// Two elements are equivalent if they compare equal under `Ord`. References
/// occur in input order, including when equivalent elements appear in separate
/// parts of the slice. All returned references borrow from the input directly.
#[must_use]
pub fn stable_unique<T: Ord>(items: &[T]) -> Vec<&T> {
    let mut seen = BTreeSet::new();
    items.iter().filter(|&item| seen.insert(item)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_first_occurrence_in_input_order() {
        let items = [
            String::from("bat"),
            String::from("ant"),
            String::from("bat"),
            String::from("cow"),
            String::from("ant"),
        ];
        let unique = stable_unique(&items);
        assert_eq!(unique, [&items[0], &items[1], &items[3]]);
        assert!(std::ptr::eq(unique[0], std::ptr::from_ref(&items[0])));
        assert!(std::ptr::eq(unique[1], std::ptr::from_ref(&items[1])));
    }

    #[test]
    fn handles_empty_singleton_identical_and_distinct_items() {
        assert_eq!(stable_unique::<u8>(&[]), [] as [&u8; 0]);
        assert_eq!(stable_unique(&[7]), [&7]);
        assert_eq!(stable_unique(&[7, 7, 7]), [&7]);
        assert_eq!(stable_unique(&[3, 1, 2]), [&3, &1, &2]);
    }
}
