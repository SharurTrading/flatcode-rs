//! Mean Reciprocal Rank (MRR@k) and Hit@k metrics in integer basis points.
//!
//! ```rust
//! use app_components::mrr_basis_points::mrr_and_hit_at_k_bps;
//! use app_components::mrr_basis_points::RankingMetricsBps;
//!
//! let q1: (&[u64], &[u64]) = (&[1, 2, 3], &[1]);
//! let q2: (&[u64], &[u64]) = (&[9, 8, 7], &[8]);
//! let metrics = mrr_and_hit_at_k_bps([q1, q2], 3);
//! assert_eq!(
//!     metrics,
//!     Some(RankingMetricsBps {
//!         mrr_bps: 7_500,
//!         hit_at_k_bps: 10_000,
//!         query_count: 2,
//!     })
//! );
//! assert_eq!(mrr_and_hit_at_k_bps(Vec::<(&[u64], &[u64])>::new(), 3), None);
//! ```

use std::collections::BTreeSet;

// Fixed-point scale = 10_000 bps * 1_000_000_000 sub-units to avoid double rounding.
const SUBUNITS_PER_BP: u128 = 1_000_000_000;
const MRR_SCALE: u128 = 10_000_000_000_000;

/// Aggregate retrieval metrics scaled to integer basis points (`0..=10_000`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RankingMetricsBps {
    /// Mean Reciprocal Rank at `k`, rounded half-up to the nearest basis point.
    pub mrr_bps: u16,
    /// Fraction of queries with at least one relevant item in top `k` (`0..=10_000`).
    pub hit_at_k_bps: u16,
    /// Number of queries evaluated.
    pub query_count: usize,
}

/// Computes `MRR@k` and `Hit@k` in integer basis points (`0..=10_000`) across
/// `(ranked, relevant)` query evaluation runs without floating-point arithmetic.
///
/// Returns `None` when `k == 0` or no queries were supplied, distinguishing
/// empty evaluation sets from zero-hit runs (`Some(RankingMetricsBps { mrr_bps: 0, hit_at_k_bps: 0, .. })`).
/// For each query, only the first relevant match in the top-`k` prefix contributes.
#[must_use]
pub fn mrr_and_hit_at_k_bps<'a, T: Ord + 'a>(
    runs: impl IntoIterator<Item = (&'a [T], &'a [T])>,
    k: usize,
) -> Option<RankingMetricsBps> {
    if k == 0 {
        return None;
    }
    let mut query_count: usize = 0;
    let mut hit_count: usize = 0;
    let mut sum_rr_scaled: u128 = 0;

    for (ranked, relevant) in runs {
        query_count = query_count.saturating_add(1);
        if relevant.is_empty() || ranked.is_empty() {
            continue;
        }
        let relevant_set: BTreeSet<&T> = relevant.iter().collect();
        if let Some((idx, _)) = ranked
            .iter()
            .take(k)
            .enumerate()
            .find(|(_, item)| relevant_set.contains(*item))
        {
            hit_count = hit_count.saturating_add(1);
            let rank = u64::try_from(idx.saturating_add(1)).unwrap_or(u64::MAX);
            let rr = MRR_SCALE.checked_div(u128::from(rank)).unwrap_or(0);
            sum_rr_scaled = sum_rr_scaled.saturating_add(rr);
        }
    }

    if query_count == 0 {
        return None;
    }
    let count_u128 = u128::from(u64::try_from(query_count).unwrap_or(u64::MAX));
    let mrr_bps = round_div_bps(sum_rr_scaled, count_u128, SUBUNITS_PER_BP);
    let hits_u128 = u128::from(u64::try_from(hit_count).unwrap_or(u64::MAX));
    let hit_at_k_bps = round_div_bps(hits_u128.saturating_mul(10_000), count_u128, 1);
    Some(RankingMetricsBps {
        mrr_bps,
        hit_at_k_bps,
        query_count,
    })
}

fn round_div_bps(numerator: u128, query_count: u128, scale: u128) -> u16 {
    let Some(denom) = query_count.checked_mul(scale) else {
        return 0;
    };
    let half = denom.checked_div(2).unwrap_or(0);
    let rounded = numerator
        .saturating_add(half)
        .checked_div(denom)
        .unwrap_or(0)
        .min(10_000);
    u16::try_from(rounded).unwrap_or(10_000)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_empty_runs_and_zero_cutoff_from_zero_hits() {
        let empty: Vec<(&[u64], &[u64])> = Vec::new();
        assert_eq!(mrr_and_hit_at_k_bps(empty, 5), None);
        assert_eq!(
            mrr_and_hit_at_k_bps([(&[1_u64][..], &[1_u64][..])], 0),
            None
        );

        let misses = mrr_and_hit_at_k_bps(
            [(&[1_u64, 2][..], &[9_u64][..]), (&[][..], &[3_u64][..])],
            5,
        );
        assert_eq!(
            misses,
            Some(RankingMetricsBps {
                mrr_bps: 0,
                hit_at_k_bps: 0,
                query_count: 2,
            })
        );
    }

    #[test]
    fn computes_exact_mrr_and_hit_at_k_with_cutoff_and_duplicates() {
        // Ranks: 3 (1/3), 6 (1/6), miss beyond k=6 => mean = (1/3 + 1/6) / 3 = 1/6 = 1667 bps.
        let r1 = [10, 20, 30, 30, 40, 50];
        let rel1 = [30, 40];
        let r2 = [1, 2, 3, 4, 5, 6];
        let rel2 = [6];
        let r3 = [1, 2, 3, 4, 5, 6, 7];
        let rel3 = [7];

        let at_6 = mrr_and_hit_at_k_bps(
            [
                (&r1[..], &rel1[..]),
                (&r2[..], &rel2[..]),
                (&r3[..], &rel3[..]),
            ],
            6,
        );
        assert_eq!(
            at_6,
            Some(RankingMetricsBps {
                mrr_bps: 1_667,
                hit_at_k_bps: 6_667,
                query_count: 3,
            })
        );

        let exact_quarter = mrr_and_hit_at_k_bps([(&r1[..], &rel1[..]), (&r2[..], &rel2[..])], 6);
        assert_eq!(
            exact_quarter,
            Some(RankingMetricsBps {
                mrr_bps: 2_500,
                hit_at_k_bps: 10_000,
                query_count: 2,
            })
        );
    }
}
