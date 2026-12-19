//! Rank latest records by offset and limit.
//!
//! ```rust
//! use app_components::latest_ranked_slice::latest_ranked_slice;
//! // Largest tuple wins. Reverse only the fields where smaller wins.
//! let offers = [(1, 4, 5), (2, 6, 9), (3, 6, 7)];
//! let keep = |offer: &(u32, u32, u32)| offer.1 >= 4;
//! let rank = |&(_, quality, cost): &(u32, u32, u32)| (quality, std::cmp::Reverse(cost));
//! // Pass the predicate directly. The function checks offset + limit.
//! let result = latest_ranked_slice(&offers, |r| r.0, |_| 1, keep, rank, 0, 2);
//! assert!(matches!(result, Ok(page) if page.rows == [&offers[2], &offers[1]] && page.total == 3));
//! ```

use crate::{
    last_revision::last_revision,
    offset_window::{OffsetOverflow, offset_window},
    ranked_offset::ranked_offset,
    ranked_page::RankedPage,
};
/// Resolve highest revision per key, filter once, rank descending and paginate with total.
/// Last wins revision ties. Equal ranks use ascending key. Zero limit counts all matches. Overflow fails before callbacks.
///
/// # Errors
/// Returns `OffsetOverflow` when the exclusive end exceeds `usize::MAX`.
pub fn latest_ranked_slice<'a, T, K: Ord, R: Ord, S: Ord>(
    items: &'a [T],
    key: impl FnMut(&'a T) -> K,
    revision: impl FnMut(&'a T) -> R,
    mut keep: impl FnMut(&'a T) -> bool,
    rank: impl FnMut(&'a T) -> S,
    offset: usize,
    limit: usize,
) -> Result<RankedPage<'a, T>, OffsetOverflow> {
    let window = offset_window(offset, limit)?;
    let latest = last_revision(items, key, revision);
    Ok(ranked_offset(
        latest.into_values().filter(|row| keep(*row)),
        rank,
        &window,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_only_winners_then_offsets_into_a_rank_tie() {
        let rows = [
            (2, 1, 8),
            (1, 2, 6),
            (2, 1, 6),
            (3, 1, 9),
            (1, 1, 50),
            (4, 1, 0),
        ];
        let mut seen = Vec::new();
        let page = latest_ranked_slice(
            &rows,
            |r| r.0,
            |r| r.1,
            |r| {
                seen.push(r.2);
                r.2 > 0
            },
            |r| r.2,
            1,
            2,
        )
        .unwrap();
        assert_eq!(seen, [6, 6, 9, 0]);
        assert_eq!(page.rows, [&rows[1], &rows[2]]);
        assert_eq!(page.total, 3);
    }

    #[test]
    fn rejects_an_overflowing_end_before_reading_records() {
        let mut read = false;
        let result = latest_ranked_slice(
            &[1],
            |r| {
                read = true;
                *r
            },
            |_| 0,
            |_| true,
            |_| 0,
            usize::MAX,
            1,
        );
        assert_eq!(result, Err(OffsetOverflow));
        assert!(!read);
    }

    #[test]
    fn zero_limit_still_counts_each_eligible_winner() {
        let page =
            latest_ranked_slice(&[3, 3, 4], |r| *r, |_| true, |_| true, |_| 0, 0, 0).unwrap();
        assert_eq!(page.rows, [] as [&i32; 0]);
        assert_eq!(page.total, 2);
    }
}
