//! Required and excluded words.

use crate::{
    all_terms::all_terms, term_locations::term_locations, term_postings::TermPostings,
    term_scores::term_scores,
};
use std::collections::BTreeSet;
/// Find document IDs containing every required word and none of the excluded words.
/// Start from caller supplied candidate IDs. Empty required words keep the candidates. Exclusions win ties.
#[must_use]
pub fn include_exclude(
    index: &TermPostings,
    scope: &BTreeSet<u64>,
    required: &str,
    excluded: &str,
) -> BTreeSet<u64> {
    let mut result = if term_locations(required).is_empty() {
        scope.clone()
    } else {
        all_terms(index, required)
            .intersection(scope)
            .copied()
            .collect()
    };
    for id in term_scores(index, excluded).keys() {
        result.remove(id);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_terms_must_share_a_document_and_any_exclusion_removes_it() {
        let mut index = TermPostings::default();
        index.replace(1, "Blue boat");
        index.replace(2, "Blue boat damaged");
        index.replace(3, "Blue car");
        index.replace(4, "Blue boat");
        assert_eq!(
            include_exclude(
                &index,
                &BTreeSet::from([1, 2, 3]),
                "boat BLUE",
                "lost damaged"
            ),
            BTreeSet::from([1])
        );
    }

    #[test]
    fn empty_terms_preserve_the_caller_scope_including_unindexed_rows() {
        let scope = BTreeSet::from([7, 9]);
        assert_eq!(
            include_exclude(&TermPostings::default(), &scope, "", ""),
            scope
        );
    }
}
