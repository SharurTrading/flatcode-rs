//! Grouped faceted filtering.

use std::collections::{BTreeMap, BTreeSet};
/// Combine alternative tags within each group and require every selected group.
/// Only narrow the initial candidates. Skip empty groups. Unknown tags match nothing.
#[must_use]
pub fn facet_filter<K: Ord>(
    candidates: &BTreeSet<u64>,
    index: &BTreeMap<K, BTreeSet<u64>>,
    groups: &[Vec<K>],
) -> BTreeSet<u64> {
    let mut result = candidates.clone();
    for group in groups.iter().filter(|group| !group.is_empty()) {
        result.retain(|id| {
            group
                .iter()
                .any(|value| index.get(value).is_some_and(|matches| matches.contains(id)))
        });
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unions_colors_intersects_sizes_and_cannot_expand_the_candidate_set() {
        let index = BTreeMap::from([
            ("red", BTreeSet::from([1, 2])),
            ("blue", BTreeSet::from([3, 4])),
            ("small", BTreeSet::from([1, 3, 4])),
        ]);
        assert_eq!(
            facet_filter(
                &BTreeSet::from([1, 2, 3]),
                &index,
                &[vec!["red", "blue"], vec!["small"]]
            ),
            BTreeSet::from([1, 3])
        );
    }

    #[test]
    fn empty_and_unknown_choices_have_different_meanings() {
        let ids = BTreeSet::from([1]);
        assert_eq!(facet_filter::<u8>(&ids, &BTreeMap::new(), &[vec![]]), ids);
        assert_eq!(
            facet_filter(&ids, &BTreeMap::new(), &[vec![7]]),
            BTreeSet::new()
        );
    }
}
