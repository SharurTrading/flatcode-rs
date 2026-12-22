//! Bounded optimal string alignment (Damerau-Levenshtein) fuzzy term matcher.
//!
//! ```rust
//! use app_components::fuzzy_term_match::fuzzy_rank_terms;
//! let osa_distance_within = app_components::fuzzy_term_match::osa_distance_within;
//!
//! assert_eq!(osa_distance_within("teh", "the", 1), Some(1));
//! assert_eq!(osa_distance_within("rust", "python", 2), None);
//!
//! let ranked = fuzzy_rank_terms("flie", &["file", "flies", "flag", "open"], 1, 5);
//! assert_eq!(
//!     ranked.iter().map(|m| m.term).collect::<Vec<_>>(),
//!     vec!["flies", "file"]
//! );
//! ```

/// A ranked fuzzy candidate returned by [`fuzzy_rank_terms`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FuzzyMatch<'a> {
    /// Original candidate term.
    pub term: &'a str,
    /// Edit distance under optimal string alignment (adjacent swap = 1).
    pub distance: usize,
    /// Whether the candidate begins with the query (case-insensitive Unicode lowercase).
    pub is_prefix: bool,
}

/// Computes optimal string alignment distance (insert, delete, substitute,
/// adjacent transposition) between Unicode scalar sequences, returning `None`
/// when the true distance exceeds `max_distance`.
///
/// Uses a banded DP strip of width `2 * max_distance + 1` with early row exit.
#[must_use]
pub fn osa_distance_within(query: &str, candidate: &str, max_distance: usize) -> Option<usize> {
    let a: Vec<char> = query.chars().collect();
    let b: Vec<char> = candidate.chars().collect();
    if a.len().abs_diff(b.len()) > max_distance {
        return None;
    }
    if a.is_empty() {
        return Some(b.len());
    }
    if b.is_empty() {
        return Some(a.len());
    }
    let cols = b.len().saturating_add(1);
    let inf = max_distance.saturating_add(1);
    let mut prev_prev = vec![inf; cols];
    let mut prev: Vec<usize> = (0..cols).map(|j| j.min(inf)).collect();
    let mut curr = vec![inf; cols];

    for (i_idx, &ca) in a.iter().enumerate() {
        let i = i_idx.saturating_add(1);
        curr.fill(inf);
        let j_start = i.saturating_sub(max_distance).max(1);
        let j_end = i.saturating_add(max_distance).min(b.len());
        curr[0] = i.min(inf);
        let mut row_min = curr[0];

        for j in j_start..=j_end {
            let j_idx = j.saturating_sub(1);
            let cb = b[j_idx];
            let cost = usize::from(ca != cb);
            let delete = prev[j].saturating_add(1);
            let insert = curr[j_idx].saturating_add(1);
            let substitute = prev[j_idx].saturating_add(cost);
            let mut best = delete.min(insert).min(substitute);
            if i_idx > 0
                && j_idx > 0
                && ca == b[j_idx.saturating_sub(1)]
                && a[i_idx.saturating_sub(1)] == cb
            {
                let transpose = prev_prev[j_idx.saturating_sub(1)].saturating_add(1);
                best = best.min(transpose);
            }
            let capped = best.min(inf);
            curr[j] = capped;
            row_min = row_min.min(capped);
        }
        if row_min > max_distance {
            return None;
        }
        std::mem::swap(&mut prev_prev, &mut prev);
        std::mem::swap(&mut prev, &mut curr);
    }

    let final_dist = prev[b.len()];
    (final_dist <= max_distance).then_some(final_dist)
}

/// Ranks candidates within `max_distance` edits of `query` using Unicode
/// lowercase comparison while preserving original candidate text.
///
/// Duplicate candidate strings are kept as supplied. Ordering: smallest edit
/// distance, prefix matches before non-prefix matches, shorter Unicode scalar
/// length first, then lexical tie-break.
#[must_use]
pub fn fuzzy_rank_terms<'a>(
    query: &str,
    candidates: &[&'a str],
    max_distance: usize,
    limit: usize,
) -> Vec<FuzzyMatch<'a>> {
    if limit == 0 {
        return Vec::new();
    }
    let query_lower = query.to_lowercase();
    let mut matches = Vec::new();
    for &term in candidates {
        let cand_lower = term.to_lowercase();
        if let Some(distance) = osa_distance_within(&query_lower, &cand_lower, max_distance) {
            matches.push(FuzzyMatch {
                term,
                distance,
                is_prefix: cand_lower.starts_with(&query_lower),
            });
        }
    }
    matches.sort_by(|a, b| {
        a.distance
            .cmp(&b.distance)
            .then_with(|| b.is_prefix.cmp(&a.is_prefix))
            .then_with(|| a.term.chars().count().cmp(&b.term.chars().count()))
            .then_with(|| a.term.cmp(b.term))
    });
    matches.truncate(limit);
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn treats_adjacent_transposition_as_single_edit() {
        assert_eq!(osa_distance_within("teh", "the", 1), Some(1));
        assert_eq!(osa_distance_within("recieve", "receive", 1), Some(1));
        assert_eq!(osa_distance_within("ab", "ba", 0), None);
    }

    #[test]
    fn prunes_candidates_exceeding_distance_budget_and_handles_unicode() {
        assert_eq!(osa_distance_within("café", "cafe", 1), Some(1));
        assert_eq!(osa_distance_within("", "abc", 3), Some(3));
        assert_eq!(osa_distance_within("", "abcd", 3), None);
        assert_eq!(osa_distance_within("kitten", "sitting", 2), None);
        assert_eq!(osa_distance_within("kitten", "sitting", 3), Some(3));
    }

    #[test]
    fn ranks_by_distance_prefix_scalar_length_and_unicode_case_folding() {
        let terms = ["zebra", "file_open", "File", "flie", "flag", "filer"];
        let ranked = fuzzy_rank_terms("file", &terms, 1, 10);
        assert_eq!(
            ranked.iter().map(|m| m.term).collect::<Vec<_>>(),
            vec!["File", "filer", "flie"]
        );
        assert_eq!(ranked[0].distance, 0);
        assert!(ranked[1].is_prefix);
        assert!(!ranked[2].is_prefix);
        assert_eq!(fuzzy_rank_terms("file", &terms, 2, 0), []);

        let unicode_tie = fuzzy_rank_terms("ab", &["zbx", "éé"], 2, 5);
        assert_eq!(unicode_tie[0].term, "éé");
        let folded = fuzzy_rank_terms("CAFÉ", &["café"], 0, 5);
        assert_eq!(folded.len(), 1);
    }

    #[test]
    fn matches_reference_osa_on_small_strings() {
        fn ref_osa(a: &[char], b: &[char]) -> usize {
            let mut dp = vec![vec![0_usize; b.len().saturating_add(1)]; a.len().saturating_add(1)];
            for (i, row) in dp.iter_mut().enumerate() {
                row[0] = i;
            }
            for (j, cell) in dp[0].iter_mut().enumerate() {
                *cell = j;
            }
            for i in 1..=a.len() {
                for j in 1..=b.len() {
                    let i1 = i.saturating_sub(1);
                    let j1 = j.saturating_sub(1);
                    let cost = usize::from(a[i1] != b[j1]);
                    let mut best = dp[i1][j]
                        .saturating_add(1)
                        .min(dp[i][j1].saturating_add(1))
                        .min(dp[i1][j1].saturating_add(cost));
                    if i > 1
                        && j > 1
                        && a[i1] == b[j.saturating_sub(2)]
                        && a[i.saturating_sub(2)] == b[j1]
                    {
                        best = best
                            .min(dp[i.saturating_sub(2)][j.saturating_sub(2)].saturating_add(1));
                    }
                    dp[i][j] = best;
                }
            }
            dp[a.len()][b.len()]
        }

        let words = ["", "a", "ab", "ba", "abc", "acb", "ca", "cab", "bc"];
        for left in words {
            for right in words {
                let lc: Vec<char> = left.chars().collect();
                let rc: Vec<char> = right.chars().collect();
                let expected = ref_osa(&lc, &rc);
                for limit in 0..=4 {
                    let got = osa_distance_within(left, right, limit);
                    let want = (expected <= limit).then_some(expected);
                    assert_eq!(got, want, "left={left} right={right} limit={limit}");
                }
            }
        }
    }
}
