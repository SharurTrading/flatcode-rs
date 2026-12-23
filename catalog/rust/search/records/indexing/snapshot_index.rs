//! Ranked keyword search over borrowed records.

use crate::{page_range::page_range, ranked_page::ranked_page};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
};

/// A read-only index that borrows its records for the lifetime of the snapshot.
#[derive(Debug)]
pub struct SnapshotIndex<'a, T> {
    records: BTreeMap<u64, &'a T>,
    counts: BTreeMap<String, BTreeMap<u64, usize>>,
}

fn words(text: &str) -> impl Iterator<Item = String> {
    text.split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
}

impl<'a, T> SnapshotIndex<'a, T> {
    /// Index whole Unicode alphanumeric words in each field of the last row per ID.
    #[must_use]
    pub fn new<const N: usize>(
        rows: impl IntoIterator<Item = &'a T>,
        key: impl Fn(&T) -> u64,
        fields: impl Fn(&'a T) -> [&'a str; N],
    ) -> Self {
        let mut records = BTreeMap::new();
        for row in rows {
            records.insert(key(row), row);
        }
        let mut counts = BTreeMap::<_, BTreeMap<u64, usize>>::new();
        for (&id, &record) in &records {
            for word in fields(record).into_iter().flat_map(words) {
                let count = counts.entry(word).or_default().entry(id).or_default();
                *count = count.saturating_add(1);
            }
        }
        Self { records, counts }
    }

    /// Resolve an ID to its original record.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&'a T> {
        self.records.get(&id).copied()
    }

    /// Return the total and a zero-based page of IDs. Blank queries browse by ID.
    /// Rank any-word matches by distinct words, then frequency, then ascending ID.
    #[must_use]
    pub fn page(&self, query: &str, page: usize, size: NonZeroUsize) -> (usize, Vec<u64>) {
        if query.trim().is_empty() {
            let total = self.records.len();
            let range = page_range(total, page, size);
            let ids = self
                .records
                .keys()
                .skip(range.start)
                .take(range.len())
                .copied()
                .collect();
            return (total, ids);
        }
        let mut scores = BTreeMap::<_, (usize, usize)>::new();
        for term in words(query).collect::<BTreeSet<_>>() {
            if let Some(hits) = self.counts.get(&term) {
                for (&id, &count) in hits {
                    let (distinct, frequency) = scores.entry(id).or_default();
                    *distinct = distinct.saturating_add(1);
                    *frequency = frequency.saturating_add(count);
                }
            }
        }
        let matches: Vec<_> = scores.into_iter().collect();
        let ranked = ranked_page(&matches, |entry| entry.1, page, size);
        (
            ranked.total,
            ranked.rows.into_iter().map(|entry| entry.0).collect(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_ids_discard_old_words_and_borrow_the_last_row() {
        let records = [(7, "old"), (7, "new")];
        let index = SnapshotIndex::new(&records, |row| row.0, |row| [row.1]);
        assert!(std::ptr::eq(index.get(7).unwrap(), records.last().unwrap()));
        assert_eq!(index.get(8), None);
        assert_eq!(index.page("old", 0, NonZeroUsize::MIN), (0, vec![]));
        assert_eq!(index.page("new", 0, NonZeroUsize::MIN), (1, vec![7]));
    }

    #[test]
    fn distinct_terms_beat_repetition_then_frequency_and_id_break_ties() {
        let records = [
            (9, "red", "ink"),
            (6, "ink", "ink"),
            (3, "ink ink", ""),
            (1, "red", ""),
        ];
        let index = SnapshotIndex::new(&records, |row| row.0, |row| [row.1, row.2]);
        let size = NonZeroUsize::new(2).unwrap();
        assert_eq!(index.page("red ink INK", 0, size), (4, vec![9, 3]));
        assert_eq!(index.page("red ink INK", 1, size), (4, vec![6, 1]));
        assert_eq!(index.page("ink", usize::MAX, size), (3, vec![]));
    }

    #[test]
    fn repeating_a_query_word_gives_it_no_extra_weight() {
        let records = [(1, "blue blue"), (2, "red")];
        let index = SnapshotIndex::new(&records, |row| row.0, |row| [row.1]);
        assert_eq!(
            index.page("red red blue", 0, NonZeroUsize::MAX),
            (2, vec![1, 2])
        );
    }

    #[test]
    fn matching_two_different_words_beats_more_repetitions_of_one() {
        let records = [(1, "red red red"), (2, "red blue")];
        let index = SnapshotIndex::new(&records, |row| row.0, |row| [row.1]);
        assert_eq!(
            index.page("red blue", 0, NonZeroUsize::MAX),
            (2, vec![2, 1])
        );
    }

    #[test]
    fn lowercases_whole_words_including_final_sigma() {
        let records = ["ΟΣ_東"];
        let index = SnapshotIndex::new(&records, |_| 4, |text| [*text]);
        assert_eq!(index.page("ος", 0, NonZeroUsize::MIN), (1, vec![4]));
        assert_eq!(index.page("東", 0, NonZeroUsize::MIN), (1, vec![4]));
        assert_eq!(index.page("ο", 0, NonZeroUsize::MIN), (0, vec![]));
    }

    #[test]
    fn only_blank_queries_browse_all_ids_including_empty_records() {
        let index = SnapshotIndex::new(&[9, 1], |id| *id, |_| [""]);
        assert_eq!(index.page(" ", 0, NonZeroUsize::MIN), (2, vec![1]));
        assert_eq!(index.page("", 1, NonZeroUsize::MIN), (2, vec![9]));
        assert_eq!(index.page("!", 0, NonZeroUsize::MIN), (0, vec![]));
    }
}
