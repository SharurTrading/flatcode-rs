//! Compose structured query clauses, phrase checks and range filters cleanly.
//!
//! ```rust
//! use app_components::composite_filter::composite_filter;
//!
//! let mut terms = app_components::composite_filter::TermPostings::default();
//! let mut texts = std::collections::BTreeMap::new();
//! let mut years = app_components::composite_filter::RangeFilter::default();
//! texts.insert(1, "rust memory safety");
//! texts.insert(2, "rust legacy tool");
//! terms.replace(1, texts[&1]);
//! terms.replace(2, texts[&2]);
//! years.replace(1, 2026_u64);
//! years.replace(2, 2020_u64);
//!
//! let scope = std::collections::BTreeSet::from([1, 2]);
//! let out = composite_filter(
//!     &terms,
//!     &scope,
//!     Some((&years, 2024_u64..)),
//!     "\"memory safety\" +rust -legacy",
//!     |id| texts.get(&id).copied(),
//! );
//! assert_eq!(out.matched, std::collections::BTreeSet::from([1]));
//! assert_eq!(out.issues, []);
//! ```

use crate::{
    all_terms::all_terms,
    phrase_candidates::phrase_candidates,
    query_clauses::{QueryClause, parse_query_clauses},
    term_locations::term_locations,
};
pub use crate::{
    query_clauses::QueryIssue, range_filter::RangeFilter, term_postings::TermPostings,
};
use std::{collections::BTreeSet, ops::RangeBounds};

/// Result of evaluating a structured query with an optional range filter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CompositeOutcome {
    /// Document IDs satisfying every required term, phrase, exclusion and
    /// optional range bound.
    pub matched: BTreeSet<u64>,
    /// Unhandled `field:value` qualifiers returned verbatim for caller policies.
    pub field_filters: Vec<(String, String)>,
    /// Non-fatal syntax issues surfaced from the user query string.
    pub issues: Vec<QueryIssue>,
}

/// Evaluates `+required`, `-excluded`, optional terms, `"exact phrase"` and an
/// optional `(range_index, bounds)` filter against `scope`.
///
/// Semantics:
/// - When `+required` terms are present, every tokenized required term must match.
/// - When optional terms are present (and no `+required` or `"phrase"` clause
///   is present), at least one tokenized optional term must match (OR union).
/// - When `"phrase"` clauses are present, every phrase must verify verbatim.
/// - Every tokenized `-excluded` term eliminates matching documents (exclusions win).
/// - Passing `None` for `range` leaves unindexed documents in `scope`; passing
///   `Some((index, bounds))` restricts to documents present in `index` within `bounds`.
#[must_use]
pub fn composite_filter<'a, K: Ord, R: RangeBounds<K>>(
    terms: &TermPostings,
    scope: &BTreeSet<u64>,
    range: Option<(&RangeFilter<K>, R)>,
    query: &str,
    lookup_text: impl Fn(u64) -> Option<&'a str>,
) -> CompositeOutcome {
    let parsed = parse_query_clauses(query);
    let mut required = Vec::new();
    let mut excluded = Vec::new();
    let mut optional = Vec::new();
    let mut phrases = Vec::new();
    let mut field_filters = Vec::new();

    for clause in parsed.clauses {
        match clause {
            QueryClause::Required(term) => required.push(term),
            QueryClause::Excluded(term) => excluded.push(term),
            QueryClause::Optional(term) => optional.push(term),
            QueryClause::Phrase(phrase) => phrases.push(phrase),
            QueryClause::FieldFilter { field, value } => {
                field_filters.push((field.to_owned(), value.to_owned()));
            }
        }
    }

    let mut candidates = match range {
        Some((index, bounds)) => index.narrow(scope, bounds),
        None => scope.clone(),
    };

    if !candidates.is_empty() {
        if !required.is_empty() {
            let req_query = required.join(" ");
            let hits = all_terms(terms, &req_query);
            candidates.retain(|id| hits.contains(id));
        } else if !optional.is_empty() && phrases.is_empty() {
            let mut any_hit = BTreeSet::new();
            for raw in optional {
                for word in term_locations(raw).into_keys() {
                    if let Some(postings) = terms.counts(&word) {
                        any_hit.extend(postings.keys().copied());
                    }
                }
            }
            candidates.retain(|id| any_hit.contains(id));
        }
    }

    if !candidates.is_empty() {
        for phrase in phrases {
            let scoped_lookup = |id| candidates.contains(&id).then(|| lookup_text(id)).flatten();
            let verified = phrase_candidates(terms, phrase, scoped_lookup);
            candidates.retain(|id| verified.contains_key(id));
            if candidates.is_empty() {
                break;
            }
        }
    }

    if !candidates.is_empty() {
        for raw in excluded {
            for word in term_locations(raw).into_keys() {
                if let Some(postings) = terms.counts(&word) {
                    candidates.retain(|id| !postings.contains_key(id));
                }
            }
            if candidates.is_empty() {
                break;
            }
        }
    }

    CompositeOutcome {
        matched: candidates,
        field_filters,
        issues: parsed.issues,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn combines_required_phrase_exclusion_range_and_surfaces_field_filters() {
        let mut terms = TermPostings::default();
        let mut range = RangeFilter::default();
        let texts = BTreeMap::from([
            (1, "fast rust parser"),
            (2, "fast rust parser deprecated"),
            (3, "rust fast parser"),
            (4, "fast rust parser"),
        ]);
        for (&id, &text) in &texts {
            terms.replace(id, text);
            range.replace(id, id.saturating_mul(10));
        }
        let scope = BTreeSet::from([1, 2, 3, 4]);
        let out = composite_filter(
            &terms,
            &scope,
            Some((&range, 10_u64..=30)),
            "\"rust parser\" +fast -deprecated! status:open",
            |id| texts.get(&id).copied(),
        );
        assert_eq!(out.matched, BTreeSet::from([1]));
        assert_eq!(
            out.field_filters,
            vec![("status".to_owned(), "open".to_owned())]
        );
        assert_eq!(out.issues, []);
    }

    #[test]
    fn optional_terms_union_after_tokenizing_and_empty_candidates_skip_lookup() {
        let mut terms = TermPostings::default();
        terms.replace(1, "alpha");
        terms.replace(2, "beta");
        terms.replace(3, "gamma");
        let scope = BTreeSet::from([1, 2, 3]);
        let out = composite_filter::<u64, std::ops::RangeFull>(
            &terms,
            &scope,
            None,
            "alpha, beta",
            |_| None,
        );
        assert_eq!(out.matched, BTreeSet::from([1, 2]));

        let calls = std::cell::Cell::new(0_usize);
        let empty = composite_filter::<u64, std::ops::RangeFull>(
            &terms,
            &BTreeSet::new(),
            None,
            "\"alpha\"",
            |_| {
                calls.set(calls.get().saturating_add(1));
                None
            },
        );
        assert_eq!(empty.matched, BTreeSet::new());
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn surfaces_unclosed_quote_issue_and_skips_range_when_none() {
        let mut terms = TermPostings::default();
        let texts = BTreeMap::from([(1, "blue sky"), (2, "green grass")]);
        for (&id, &text) in &texts {
            terms.replace(id, text);
        }
        let out = composite_filter::<u64, std::ops::RangeFull>(
            &terms,
            &BTreeSet::from([1, 2]),
            None,
            "\"blue sky",
            |id| texts.get(&id).copied(),
        );
        assert_eq!(out.matched, BTreeSet::from([1]));
        assert_eq!(out.issues.len(), 1);
    }
}
