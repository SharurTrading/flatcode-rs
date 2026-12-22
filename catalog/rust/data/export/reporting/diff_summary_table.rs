//! Keyed before/after unsigned metric diff summary with exact deltas and basis-point change.
//!
//! ```rust
//! use app_components::diff_summary_table::diff_summary_table;
//!
//! let before = [("hits", 100_u64), ("errors", 0)];
//! let after = [("hits", 125_u64), ("errors", 5)];
//! assert_eq!(
//!     diff_summary_table(&before, &after),
//!     Ok(vec![
//!         app_components::diff_summary_table::MetricDiffRow {
//!             key: "errors",
//!             before: 0,
//!             after: 5,
//!             delta: 5,
//!             change_bps: None,
//!         },
//!         app_components::diff_summary_table::MetricDiffRow {
//!             key: "hits",
//!             before: 100,
//!             after: 125,
//!             delta: 25,
//!             change_bps: Some(2_500),
//!         },
//!     ])
//! );
//! ```

use std::collections::BTreeMap;

/// Comparison result for one metric key across baseline and current snapshots.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MetricDiffRow<K> {
    /// Metric key in ascending order.
    pub key: K,
    /// Baseline value (`0` when absent from `before`).
    pub before: u64,
    /// Current value (`0` when absent from `after`).
    pub after: u64,
    /// Exact signed difference `after - before`.
    pub delta: i128,
    /// Percentage change in basis points (`10_000` bps = 100%), truncated toward zero.
    ///
    /// Always `None` when `before == 0`.
    pub change_bps: Option<i64>,
}

/// Errors returned when diffing keyed unsigned metrics.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DiffMetricError {
    /// Baseline input contained duplicate keys.
    DuplicateBefore,
    /// Comparison input contained duplicate keys.
    DuplicateAfter,
    /// Computed delta or basis-point change exceeded its output integer range.
    Overflow,
}

fn index_metrics<K: Ord>(entries: &[(K, u64)]) -> Option<BTreeMap<&K, u64>> {
    let mut map = BTreeMap::new();
    for (key, value) in entries {
        if map.insert(key, *value).is_some() {
            return None;
        }
    }
    Some(map)
}

fn compute_bps(delta: i128, before: u64) -> Result<Option<i64>, DiffMetricError> {
    if before == 0 {
        return Ok(None);
    }
    let scaled = delta.checked_mul(10_000).ok_or(DiffMetricError::Overflow)?;
    let bps = scaled
        .checked_div(i128::from(before))
        .ok_or(DiffMetricError::Overflow)?;
    Ok(Some(
        i64::try_from(bps).map_err(|_| DiffMetricError::Overflow)?,
    ))
}

/// Compares keyed unsigned metrics in ascending key order.
///
/// Keys missing from one snapshot are treated as `0` on that side. Zero baselines
/// report `change_bps: None` instead of dividing by zero or producing floating-point `NaN`.
///
/// # Errors
/// Returns [`DiffMetricError`] on duplicate keys in either snapshot or if `change_bps`
/// does not fit in `i64`.
pub fn diff_summary_table<K: Ord + Clone>(
    before: &[(K, u64)],
    after: &[(K, u64)],
) -> Result<Vec<MetricDiffRow<K>>, DiffMetricError> {
    let before_map = index_metrics(before).ok_or(DiffMetricError::DuplicateBefore)?;
    let after_map = index_metrics(after).ok_or(DiffMetricError::DuplicateAfter)?;
    let mut combined: BTreeMap<&K, (u64, u64)> = BTreeMap::new();
    for (key, value) in before_map {
        combined.entry(key).or_insert((0, 0)).0 = value;
    }
    for (key, value) in after_map {
        combined.entry(key).or_insert((0, 0)).1 = value;
    }

    let mut rows = Vec::with_capacity(combined.len());
    for (key, (old, new)) in combined {
        let delta = i128::from(new)
            .checked_sub(i128::from(old))
            .ok_or(DiffMetricError::Overflow)?;
        let change_bps = compute_bps(delta, old)?;
        rows.push(MetricDiffRow {
            key: key.clone(),
            before: old,
            after: new,
            delta,
            change_bps,
        });
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_positive_negative_zero_baseline_and_absent_keys() {
        let before = [("drop", 3_u64), ("gone", 10), ("rise", 3), ("same", 5)];
        let after = [("drop", 2_u64), ("new", 7), ("rise", 4), ("same", 5)];
        let diff = diff_summary_table(&before, &after).expect("unique keys");
        assert_eq!(
            diff,
            [
                MetricDiffRow {
                    key: "drop",
                    before: 3,
                    after: 2,
                    delta: -1,
                    change_bps: Some(-3_333),
                },
                MetricDiffRow {
                    key: "gone",
                    before: 10,
                    after: 0,
                    delta: -10,
                    change_bps: Some(-10_000),
                },
                MetricDiffRow {
                    key: "new",
                    before: 0,
                    after: 7,
                    delta: 7,
                    change_bps: None,
                },
                MetricDiffRow {
                    key: "rise",
                    before: 3,
                    after: 4,
                    delta: 1,
                    change_bps: Some(3_333),
                },
                MetricDiffRow {
                    key: "same",
                    before: 5,
                    after: 5,
                    delta: 0,
                    change_bps: Some(0),
                },
            ]
        );
    }

    #[test]
    fn rejects_duplicates_and_basis_point_overflow() {
        assert_eq!(
            diff_summary_table(&[("a", 1), ("a", 2)], &[]),
            Err(DiffMetricError::DuplicateBefore)
        );
        assert_eq!(
            diff_summary_table(&[], &[("a", 1), ("a", 2)]),
            Err(DiffMetricError::DuplicateAfter)
        );
        assert_eq!(
            diff_summary_table(&[("a", 1)], &[("a", u64::MAX)]),
            Err(DiffMetricError::Overflow)
        );
    }

    #[test]
    fn handles_empty_snapshots_and_both_zero() {
        assert_eq!(diff_summary_table(&[] as &[(&str, u64)], &[]), Ok(vec![]));
        assert_eq!(
            diff_summary_table(&[("z", 0)], &[("z", 0)]),
            Ok(vec![MetricDiffRow {
                key: "z",
                before: 0,
                after: 0,
                delta: 0,
                change_bps: None,
            }])
        );
    }
}
