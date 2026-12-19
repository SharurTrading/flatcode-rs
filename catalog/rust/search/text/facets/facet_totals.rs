//! Facet counts for current results.

use std::collections::{BTreeMap, BTreeSet};
/// Count distinct matching documents for every tag within a candidate set.
/// Retain known tags with zero matches. Unknown document IDs never contribute.
#[must_use]
pub fn facet_totals<'a, K: Ord>(
    index: &'a BTreeMap<K, BTreeSet<u64>>,
    results: &BTreeSet<u64>,
) -> BTreeMap<&'a K, usize> {
    index
        .iter()
        .map(|(tag, ids)| (tag, ids.intersection(results).count()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_document_contributes_to_each_of_its_facets() {
        let index = BTreeMap::from([
            ("A", BTreeSet::from([1, 2])),
            ("B", BTreeSet::from([2, 3])),
            ("C", BTreeSet::from([4])),
        ]);
        assert_eq!(
            facet_totals(&index, &BTreeSet::from([1, 2, 9])),
            BTreeMap::from([(&"A", 2), (&"B", 1), (&"C", 0)])
        );
    }

    #[test]
    fn an_empty_result_keeps_known_options() {
        let index = BTreeMap::from([(7, BTreeSet::from([1]))]);
        assert_eq!(
            facet_totals(&index, &BTreeSet::new()),
            BTreeMap::from([(&7, 0)])
        );
    }
}
