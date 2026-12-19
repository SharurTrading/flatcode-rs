//! Ranked cursor over unsorted records.

use crate::keyset_page::keyset_page;
use std::{cmp::Reverse, num::NonZeroUsize};
/// Rows in rank order and a continuation key.
pub type CursorPage<'a, T, S, K> = (Vec<&'a T>, Option<(S, K)>);
/// Order a snapshot by descending score and ascending ID, then resume after a score and ID pair.
/// Unique IDs and stable scores within the snapshot. Returns borrowed rows plus the next cursor if needed.
#[must_use]
pub fn ranked_cursor<'a, T, S: Ord + Copy, K: Ord + Copy>(
    rows: &'a [T],
    score: impl Fn(&'a T) -> S,
    id: impl Fn(&'a T) -> K,
    after: Option<(S, K)>,
    size: NonZeroUsize,
) -> CursorPage<'a, T, S, K> {
    let mut ranked: Vec<_> = rows
        .iter()
        .map(|r| ((Reverse(score(r)), id(r)), r))
        .collect();
    ranked.sort_by_key(|r| r.0);
    let cursor = after.map(|(s, k)| (Reverse(s), k));
    let (page, next) = keyset_page(&ranked, cursor.as_ref(), size, |row| row.0);
    (
        page.iter().map(|row| row.1).collect(),
        next.map(|(Reverse(s), k)| (s, k)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumes_inside_a_tie_in_an_unsorted_snapshot() {
        let rows = [(5, 3), (6, 4), (5, 1), (2, 0)];
        let page = ranked_cursor(&rows, |r| r.0, |r| r.1, Some((5, 1)), NonZeroUsize::MIN);
        assert_eq!(page, (vec![&rows[0]], Some((5, 3))));
    }

    #[test]
    fn empty_snapshot_has_no_continuation() {
        assert_eq!(
            ranked_cursor(&[] as &[i32], |r| *r, |r| *r, None, NonZeroUsize::MIN),
            (vec![], None)
        );
    }
}
