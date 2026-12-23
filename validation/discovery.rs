//! Search indexes must stay consistent across edits and rejected replacements.
use crate::{
    composite_filter::composite_filter,
    faceted_record_index::FacetedRecordIndex,
    incremental_field_index::IncrementalFieldIndex,
    query_suggestion_ranker::{QuerySuggestionRanker, SuggestionKind},
    range_filter::RangeFilter,
    term_postings::TermPostings,
    weighted_field_postings::WeightedFieldPostings,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
};

#[test]
fn a_document_edit_changes_tags_rank_and_counts_together() {
    bolero::check!()
        .with_iterations(1024)
        .with_type::<[(u8, u8); 12]>()
        .for_each(|edits| {
            let mut catalog = FacetedRecordIndex::default();
            let mut weighted = IncrementalFieldIndex::new(&[5, 1]).expect("two weighted fields");
            let mut documents = BTreeMap::new();
            for &(id, action) in edits {
                let id = u64::from(id % 6);
                let tag = action % 3;
                let title = if action & 4 == 0 { "cold" } else { "dry" };
                let body = if action & 8 == 0 { "cold" } else { "storage" };
                if action % 5 == 0 {
                    assert_eq!(weighted.remove(id), catalog.remove(id));
                    documents.remove(&id);
                } else {
                    let previous =
                        catalog.replace(id, action, &format!("{title} {body}"), [tag, tag]);
                    assert_eq!(
                        weighted
                            .replace(id, action, &[title, body], [tag, tag])
                            .expect("both fields"),
                        previous
                    );
                    let score = match (title, body) {
                        ("cold", "cold") => 6,
                        ("cold", _) => 5,
                        (_, "cold") => 1,
                        _ => 0,
                    };
                    documents.insert(id, (tag, score));
                    let rejected = weighted.replace(id, 255, &["wrong"], [9]).unwrap_err();
                    assert_eq!(rejected.record, 255);
                    assert_eq!(weighted.get(id), Some(&action));
                }
            }
            assert_eq!(weighted.is_empty(), documents.is_empty());
            let size = NonZeroUsize::new(2).expect("two results");
            let mut matches: Vec<_> = documents
                .iter()
                .filter_map(|(&id, &(tag, score))| (tag != 2 && score > 0).then_some((id, score)))
                .collect();
            let filters = [vec![0, 1]];
            let facets = catalog.page("cold", &filters, 0, size);
            assert_eq!(facets.total, matches.len());
            assert!(
                facets
                    .ids
                    .iter()
                    .copied()
                    .eq(matches.iter().take(2).map(|p| p.0))
            );
            for tag in 0..3 {
                let live = documents.values().any(|&(t, _)| t == tag);
                let count = matches
                    .iter()
                    .filter(|(id, _)| documents[id].0 == tag)
                    .count();
                assert_eq!(facets.counts.get(&tag).copied(), live.then_some(count));
            }
            matches.sort_by_key(|&(_, score)| std::cmp::Reverse(score));
            for page in 0_usize..4 {
                let ranked = weighted.page("cold", &filters, page, size);
                assert_eq!(ranked.total, matches.len());
                assert!(
                    ranked.hits.iter().map(|h| (h.id, h.score)).eq(matches
                        .iter()
                        .copied()
                        .skip(page.saturating_mul(2))
                        .take(2))
                );
            }
        });
}

#[test]
fn a_scoped_phrase_search_excludes_unavailable_or_repriced_stock() {
    bolero::check!()
        .with_iterations(1024)
        .with_type::<[(u8, u8); 10]>()
        .for_each(|edits| {
            let texts = ["blue van", "blue cargo van", "blue van sold", "white van"];
            let mut prices = RangeFilter::default();
            let mut terms = TermPostings::default();
            let mut stock = BTreeMap::new();
            for &(code, price) in edits {
                let id = u64::from(code % 6);
                let text = texts[usize::from(price % 4)];
                prices.replace(id, price);
                terms.replace(id, text);
                stock.insert(id, (text, price));
            }
            assert!(!prices.is_empty());
            let scope = BTreeSet::from([0, 1, 2, 4]);
            let found = composite_filter(
                &terms,
                &scope,
                Some((&prices, 20..150)),
                r#""blue van" -sold"#,
                |id| stock.get(&id).map(|p| p.0),
            );
            let expected = stock
                .iter()
                .filter_map(|(&id, &(text, price))| {
                    (scope.contains(&id) && (20..150).contains(&price) && text == "blue van")
                        .then_some(id)
                })
                .collect::<BTreeSet<_>>();
            assert_eq!(found.issues, Vec::new());
            assert_eq!(found.matched, expected);
        });
}

#[test]
fn weighted_postings_do_not_keep_removed_document_ids() {
    let mut index = WeightedFieldPostings::new(&[3, 1]).expect("positive weights");
    assert_eq!(index.field_count(), 2);
    index.replace(2, &["cargo", "van"]).expect("two fields");
    index.replace(7, &["cold", "van"]).expect("two fields");
    assert!(index.remove(2));
    assert_eq!(index.len(), 1);
    assert_eq!(index.doc_ids(), vec![7]);
    assert_eq!(index.search("cargo"), Vec::new());
}

#[test]
fn a_prefix_beats_a_popular_typo_and_no_term_appears_twice() {
    bolero::check!()
        .with_iterations(1024)
        .with_type::<(u64, u64)>()
        .for_each(|&(a, b)| {
            let mut ranker = QuerySuggestionRanker::default();
            ranker.insert("van", a);
            ranker.insert("Vans", b);
            ranker.insert("vat", u64::MAX);
            let hits = ranker.suggest("van", 1, 3);
            let order = if a >= b {
                ["van", "Vans", "vat"]
            } else {
                ["Vans", "van", "vat"]
            };
            assert!(hits.iter().map(|h| h.term).eq(order));
            assert_eq!(hits[2].kind, SuggestionKind::Fuzzy);
            assert_eq!(ranker.remove("van"), Some(a));
            assert!(
                ranker
                    .suggest("van", 1, 3)
                    .iter()
                    .map(|h| h.term)
                    .eq(["Vans", "vat"])
            );
        });
}
