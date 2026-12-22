//! Keyed as-of join aligning events to the latest prior record per key.
//!
//! Input slices may be in any order and values are borrowed without cloning.
//! When multiple right records share the same `(key, tick)`, the last one in
//! input order wins.
//!
//! ```rust
//! use app_components::asof_range_join::asof_range_join;
//!
//! let trades = [("AAPL", 10_u64, 100_i64), ("AAPL", 25, 200)];
//! let quotes = [("AAPL", 8_u64, 150_i64), ("AAPL", 12, 155)];
//! let joined = asof_range_join(&trades, &quotes, Some(5));
//! assert_eq!(
//!     joined,
//!     vec![
//!         (&"AAPL", 10, &100, Some((8, &150))),
//!         (&"AAPL", 25, &200, None),
//!     ]
//! );
//! ```

use std::collections::BTreeMap;

/// One left record paired with its matched right `(tick, value)` if any.
pub type AsofJoinRow<'a, K, L, R> = (&'a K, u64, &'a L, Option<(u64, &'a R)>);

/// Aligns each `(key, tick, left_value)` record in `left` to the latest
/// `(key, right_tick, right_value)` record in `right` with the same `key` and
/// `right_tick <= tick`, optionally bounded by `max_age`.
///
/// Output preserves the exact order and multiplicity of `left` and borrows all
/// keys and values without cloning. Equal right timestamps resolve to the last
/// occurrence in `right`.
#[must_use]
pub fn asof_range_join<'a, K: Ord, L, R>(
    left: &'a [(K, u64, L)],
    right: &'a [(K, u64, R)],
    max_age: Option<u64>,
) -> Vec<AsofJoinRow<'a, K, L, R>> {
    let mut index: BTreeMap<&'a K, Vec<(u64, &'a R)>> = BTreeMap::new();
    for (key, tick, value) in right {
        index.entry(key).or_default().push((*tick, value));
    }
    for bucket in index.values_mut() {
        bucket.sort_by_key(|&(tick, _)| tick);
    }

    let mut out = Vec::with_capacity(left.len());
    for (key, tick, l_value) in left {
        let matched = index.get(key).and_then(|bucket| {
            let pos = bucket.partition_point(|&(r_tick, _)| r_tick <= *tick);
            let idx = pos.checked_sub(1)?;
            let &(r_tick, r_value) = bucket.get(idx)?;
            let age = tick.checked_sub(r_tick)?;
            if let Some(limit) = max_age
                && age > limit
            {
                return None;
            }
            Some((r_tick, r_value))
        });
        out.push((key, *tick, l_value, matched));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_latest_prior_record_per_key_with_tie_break_and_unsorted_inputs() {
        let left = [
            ("b", 10_u64, 1),
            ("a", 15, 2),
            ("a", 5, 3),
            ("missing", 100, 4),
        ];
        let right = [
            ("a", 15_u64, "first"),
            ("b", 20, "future"),
            ("a", 15, "last"),
            ("a", 10, "older"),
            ("b", 10, "exact"),
        ];
        assert_eq!(
            asof_range_join(&left, &right, None),
            vec![
                (&"b", 10, &1, Some((10, &"exact"))),
                (&"a", 15, &2, Some((15, &"last"))),
                (&"a", 5, &3, None),
                (&"missing", 100, &4, None),
            ]
        );
    }

    #[test]
    fn enforces_inclusive_max_age_staleness_window_and_empty_inputs() {
        let left = [(1_u8, 10_u64, "q0"), (1, 15, "q1"), (1, 16, "q2")];
        let right = [(1_u8, 10_u64, "r0")];
        assert_eq!(
            asof_range_join(&left, &right, Some(5)),
            vec![
                (&1, 10, &"q0", Some((10, &"r0"))),
                (&1, 15, &"q1", Some((10, &"r0"))),
                (&1, 16, &"q2", None),
            ]
        );
        assert_eq!(
            asof_range_join(&left, &right, Some(0)),
            vec![
                (&1, 10, &"q0", Some((10, &"r0"))),
                (&1, 15, &"q1", None),
                (&1, 16, &"q2", None),
            ]
        );
        let empty_left: [(u8, u64, &str); 0] = [];
        let empty_right: [(u8, u64, &str); 0] = [];
        assert_eq!(asof_range_join(&empty_left, &right, None), []);
        assert_eq!(
            asof_range_join(&[(1_u8, 5_u64, "x")], &empty_right, None),
            vec![(&1, 5, &"x", None)]
        );
    }
}
