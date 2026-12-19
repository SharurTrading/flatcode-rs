//! Minimum term coverage.

use crate::{term_postings::TermPostings, term_scores::term_scores};
use std::{cmp::Reverse, num::NonZeroUsize};
/// Rank documents matching at least a minimum number of distinct query words.
/// Order by distinct matches, then total hits and ascending ID. Repeated query words count once.
#[must_use]
pub fn minimum_terms(index: &TermPostings, query: &str, minimum: NonZeroUsize) -> Vec<u64> {
    let mut scored: Vec<_> = term_scores(index, query)
        .into_iter()
        .filter(|(_, score)| score.0 >= minimum.get())
        .collect();
    scored.sort_by_key(|&(_, score)| Reverse(score));
    scored.into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_distinct_words_beat_repetition_and_ties_use_ascending_id() {
        let mut index = TermPostings::default();
        index.replace(1, "red red red red");
        index.replace(2, "red green");
        index.replace(3, "green red red");
        index.replace(4, "red green");
        assert_eq!(
            minimum_terms(&index, "RED red green", NonZeroUsize::new(2).unwrap()),
            [3, 2, 4]
        );
    }

    #[test]
    fn empty_queries_never_meet_a_positive_minimum() {
        assert_eq!(
            minimum_terms(&TermPostings::default(), "", NonZeroUsize::MIN),
            Vec::<u64>::new()
        );
    }
}
