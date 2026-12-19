//! Keyset cursor pagination.

use std::num::NonZeroUsize;
/// Resume after a composite key and return a next cursor only when more rows exist.
/// Input sorted ascending by unique key including tie breaker. A deleted cursor still resumes at the next larger key.
#[must_use]
pub fn keyset_page<'a, T, K: Ord>(
    rows: &'a [T],
    after: Option<&K>,
    limit: NonZeroUsize,
    key: impl Fn(&T) -> K,
) -> (&'a [T], Option<K>) {
    let start = after.map_or(0, |bound| rows.partition_point(|row| key(row) <= *bound));
    let end = start.saturating_add(limit.get()).min(rows.len());
    let page = &rows[start..end];
    let next = if end < rows.len() {
        page.last().map(key)
    } else {
        None
    };
    (page, next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn breaks_score_ties_by_identity_and_stops_on_the_final_page() {
        let rows = [(3, 1), (3, 2), (4, 1)];
        let (first, cursor) = keyset_page(&rows, None, NonZeroUsize::MIN, |r| *r);
        assert_eq!(first, &rows[..1]);
        assert_eq!(cursor, Some((3, 1)));
        assert_eq!(
            keyset_page(&rows, cursor.as_ref(), NonZeroUsize::MAX, |r| *r),
            (&rows[1..], None)
        );
    }

    #[test]
    fn missing_cursor_seeks_forward_and_past_end_is_empty() {
        let rows = [1, 3, 4];
        assert_eq!(
            keyset_page(&rows, Some(&2), NonZeroUsize::MIN, |n| *n),
            (&rows[1..2], Some(3))
        );
        assert_eq!(
            keyset_page(&rows, Some(&8), NonZeroUsize::MIN, |n| *n),
            (&rows[3..], None)
        );
    }
}
