//! Stable cyclic navigation over literal text matches.
use std::ops::Range;
/// Current literal search ranges and active match.
#[derive(Default, Debug)]
pub struct MatchCursor {
    ranges: Vec<Range<usize>>,
    index: usize,
}
impl MatchCursor {
    /// Creates a search over non-overlapping, case-sensitive matches.
    #[must_use]
    pub fn new(text: &str, needle: &str) -> Self {
        let mut cursor = Self::default();
        cursor.reset(text, needle);
        cursor
    }
    /// Replaces ranges for a new query or document, selecting the first match.
    pub fn reset(&mut self, text: &str, needle: &str) {
        self.index = 0;
        self.ranges.clear();
        if !needle.is_empty() {
            self.ranges.extend(
                text.match_indices(needle)
                    .map(|(start, matched)| start..start.saturating_add(matched.len())),
            );
        }
    }
    /// Active zero-based match index and byte range, if any.
    #[must_use]
    pub fn current(&self) -> Option<(usize, &Range<usize>)> {
        self.ranges.get(self.index).map(|range| (self.index, range))
    }
    /// Total matches.
    #[must_use]
    pub fn count(&self) -> usize {
        self.ranges.len()
    }
    /// Advances cyclically, remaining empty when no matches exist.
    pub fn next_match(&mut self) {
        let next = self.index.saturating_add(1);
        self.index = if next < self.ranges.len() { next } else { 0 };
    }
    /// Moves backward cyclically, remaining empty when no matches exist.
    pub fn previous_match(&mut self) {
        self.index = self
            .index
            .checked_sub(1)
            .unwrap_or_else(|| self.ranges.len().saturating_sub(1));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn wraps_over_unicode_byte_ranges() {
        let mut cursor = MatchCursor::new("éx é", "é");
        assert_eq!(cursor.current(), Some((0, &(0..2))));
        cursor.previous_match();
        assert_eq!(cursor.current(), Some((1, &(4..6))));
        cursor.next_match();
        assert_eq!(cursor.current(), Some((0, &(0..2))));
    }
    #[test]
    fn replacing_query_clears_old_ranges_and_selection() {
        let mut cursor = MatchCursor::new("aba", "a");
        cursor.next_match();
        cursor.reset("abc", "");
        cursor.previous_match();
        assert_eq!(cursor.current(), None);
        assert_eq!(cursor.count(), 0);
    }
}
