//! Deterministic NDCG@k relevance metric scaled to integer basis points.
//!
//! ```rust
//! use app_components::ndcg_basis_points::ndcg_basis_points_at_k;
//!
//! // Perfect ordering achieves 10,000 bps (100.00%).
//! assert_eq!(ndcg_basis_points_at_k(&[3, 2, 1], &[3, 2, 1], 3), Some(10_000));
//! // All-zero ideal relevance is undefined and returns None instead of NaN.
//! assert_eq!(ndcg_basis_points_at_k(&[0, 0], &[0, 0], 2), None);
//! ```

fn dcg_at_k(grades: &[u32], k: usize) -> f64 {
    grades
        .iter()
        .take(k)
        .enumerate()
        .fold(0.0_f64, |sum, (idx, &rel)| {
            let capped = rel.min(30);
            let gain = f64::from((1_u32 << capped).saturating_sub(1));
            // Rank index + 2 fits well within f64 exact integer range for in-memory slices.
            #[allow(clippy::cast_precision_loss)]
            let discount = ((idx.saturating_add(2)) as f64).log2();
            sum + gain / discount
        })
}

/// Computes Normalized Discounted Cumulative Gain at `k` in integer basis
/// points (`0..=10_000`).
///
/// Sorts a copy of `ideal_grades` descending to compute ideal DCG. Grades
/// above `30` are capped at `30` so `2^rel` cannot overflow `u32`. If
/// `observed_grades` achieves a DCG above `ideal_grades` (e.g. caller passed
/// mismatched slices), the normalized ratio is clamped to `1.0` (`10_000` bps).
/// Returns `None` when `k == 0`, `ideal_grades` is empty, or ideal DCG is zero.
#[must_use]
// Ratio is clamped to [0.0, 1.0] before multiplying by 10_000, so result fits cleanly in 0..=10_000.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub fn ndcg_basis_points_at_k(
    observed_grades: &[u32],
    ideal_grades: &[u32],
    k: usize,
) -> Option<u16> {
    if k == 0 || ideal_grades.is_empty() {
        return None;
    }
    let mut ideal = ideal_grades.to_vec();
    ideal.sort_unstable_by(|a, b| b.cmp(a));
    let idcg = dcg_at_k(&ideal, k);
    if !idcg.is_finite() || idcg <= 0.0 {
        return None;
    }
    let dcg = dcg_at_k(observed_grades, k);
    let ratio = (dcg / idcg).clamp(0.0, 1.0);
    Some((ratio * 10_000.0).round() as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perfect_ranking_scores_ten_thousand_and_reversed_scores_lower() {
        assert_eq!(
            ndcg_basis_points_at_k(&[3, 2, 1], &[1, 3, 2], 3),
            Some(10_000)
        );
        let reversed = ndcg_basis_points_at_k(&[1, 2, 3], &[3, 2, 1], 3).unwrap();
        assert!(reversed < 10_000);
        assert!(reversed > 0);
    }

    #[test]
    fn undefined_ideal_or_zero_cutoff_returns_none_without_nan() {
        assert_eq!(ndcg_basis_points_at_k(&[0, 0], &[0, 0], 2), None);
        assert_eq!(ndcg_basis_points_at_k(&[3, 2], &[], 2), None);
        assert_eq!(ndcg_basis_points_at_k(&[3, 2], &[3, 2], 0), None);
        assert_eq!(ndcg_basis_points_at_k(&[], &[3, 2], 5), Some(0));
        assert_eq!(ndcg_basis_points_at_k(&[0, 0], &[3, 2], 2), Some(0));
    }

    #[test]
    fn respects_cutoff_k_and_clamps_extreme_grades_without_overflow() {
        assert_eq!(
            ndcg_basis_points_at_k(&[3, 0, 2], &[3, 2, 0], 1),
            Some(10_000)
        );
        assert_eq!(
            ndcg_basis_points_at_k(&[u32::MAX], &[u32::MAX], 1),
            Some(10_000)
        );
        assert_eq!(ndcg_basis_points_at_k(&[3, 1], &[3, 1], 10), Some(10_000));
    }
}
