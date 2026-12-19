//! Faceted document index.

use std::collections::{BTreeMap, BTreeSet};
/// Build an inverted index from filter values to matching document IDs.
/// Deduplicate repeated values per document. Combine tags from multiple rows for the same ID.
#[must_use]
pub fn facet_index<K: Ord>(
    assignments: impl IntoIterator<Item = (u64, K)>,
) -> BTreeMap<K, BTreeSet<u64>> {
    let mut index = BTreeMap::<K, BTreeSet<u64>>::new();
    for (id, tag) in assignments {
        index.entry(tag).or_default().insert(id);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_a_document_once_per_tag_even_with_duplicate_assignments() {
        let tags = [(3, "a"), (3, "b"), (1, "a"), (3, "a")];
        assert_eq!(
            facet_index(tags),
            BTreeMap::from([("a", BTreeSet::from([1, 3])), ("b", BTreeSet::from([3]))])
        );
    }

    #[test]
    fn empty_assignments_create_no_empty_buckets() {
        assert_eq!(facet_index::<u8>([]), BTreeMap::new());
    }
}
