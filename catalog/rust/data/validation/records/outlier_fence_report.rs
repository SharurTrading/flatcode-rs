//! Exact integer Tukey IQR outlier fence report separating missing and invalid inputs.
//!
//! Uses exact widened integer math (`i128`) with zero floating-point rounding.
//! Quartiles use the exclusive-median split of sorted valid observations.
//!
//! Given `q1_twice = 2 * Q1`, `q3_twice = 2 * Q3`, and `iqr_twice = 2 * IQR`:
//! - Exact doubled bounds are `2 * Q1 - 3 * IQR` and `2 * Q3 + 3 * IQR`
//!   (stored verbatim in quadrupled form so half-integer `3 * IQR` never truncates).
//! - An integer value `x` is flagged low iff `4 * x < 2 * q1_twice - 3 * iqr_twice`
//!   and high iff `4 * x > 2 * q3_twice + 3 * iqr_twice`.
//!
//! ```rust
//! use app_components::outlier_fence_report::outlier_fence_report;
//!
//! let samples = [
//!     app_components::outlier_fence_report::Observation::Valid(10),
//!     app_components::outlier_fence_report::Observation::Valid(12),
//!     app_components::outlier_fence_report::Observation::Valid(12),
//!     app_components::outlier_fence_report::Observation::Valid(14),
//!     app_components::outlier_fence_report::Observation::Missing,
//!     app_components::outlier_fence_report::Observation::Invalid,
//!     app_components::outlier_fence_report::Observation::Valid(100),
//!     app_components::outlier_fence_report::Observation::Valid(13),
//! ];
//! let report = outlier_fence_report(&samples);
//! assert_eq!(report.valid_count, 6);
//! assert_eq!(report.missing_count, 1);
//! assert_eq!(report.invalid_count, 1);
//! assert_eq!(report.high_outliers, vec![6]);
//! ```

/// Explicit three-state observation so missing and invalid inputs are never
/// conflated with numeric values or silently dropped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Observation {
    /// Valid signed integer reading.
    Valid(i64),
    /// Intentionally absent reading.
    Missing,
    /// Present reading that failed parsing or domain validation.
    Invalid,
}

/// Exact widened integer Tukey quartiles and fences.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TukeyFences {
    /// Exact `2 * Q1`.
    pub q1_twice: i128,
    /// Exact `2 * Q3`.
    pub q3_twice: i128,
    /// Exact `2 * IQR = q3_twice - q1_twice`.
    pub iqr_twice: i128,
    /// Exact `4 * (Q1 - 1.5 * IQR) = 2 * q1_twice - 3 * iqr_twice`.
    pub lower_fence_quad: i128,
    /// Exact `4 * (Q3 + 1.5 * IQR) = 2 * q3_twice + 3 * iqr_twice`.
    pub upper_fence_quad: i128,
}

/// Completeness counts, optional exact fences, and flagged original indices.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OutlierFenceReport {
    /// Number of [`Observation::Valid`] entries.
    pub valid_count: usize,
    /// Number of [`Observation::Missing`] entries.
    pub missing_count: usize,
    /// Number of [`Observation::Invalid`] entries.
    pub invalid_count: usize,
    /// Exact Tukey fences, or `None` when fewer than two valid values exist.
    pub fences: Option<TukeyFences>,
    /// Original zero-based indices strictly below the lower fence.
    pub low_outliers: Vec<usize>,
    /// Original zero-based indices strictly above the upper fence.
    pub high_outliers: Vec<usize>,
}

fn median_twice(sorted: &[i64]) -> Option<i128> {
    let len = sorted.len();
    if len == 0 {
        return None;
    }
    let mid = len.checked_div(2)?;
    if len.checked_rem(2) == Some(1) {
        let val = sorted.get(mid).copied()?;
        i128::from(val).checked_mul(2)
    } else {
        let low = sorted.get(mid.checked_sub(1)?).copied()?;
        let high = sorted.get(mid).copied()?;
        i128::from(low).checked_add(i128::from(high))
    }
}

/// Computes exact Tukey IQR outlier fences over valid observations while
/// counting missing and invalid entries separately.
#[must_use]
pub fn outlier_fence_report(observations: &[Observation]) -> OutlierFenceReport {
    let mut valid_with_idx: Vec<(usize, i64)> = Vec::new();
    let mut missing_count: usize = 0;
    let mut invalid_count: usize = 0;

    for (idx, obs) in observations.iter().enumerate() {
        match *obs {
            Observation::Valid(value) => valid_with_idx.push((idx, value)),
            Observation::Missing => missing_count = missing_count.saturating_add(1),
            Observation::Invalid => invalid_count = invalid_count.saturating_add(1),
        }
    }

    let valid_count = valid_with_idx.len();
    if valid_count < 2 {
        return OutlierFenceReport {
            valid_count,
            missing_count,
            invalid_count,
            fences: None,
            low_outliers: Vec::new(),
            high_outliers: Vec::new(),
        };
    }

    let mut sorted: Vec<i64> = valid_with_idx.iter().map(|&(_, v)| v).collect();
    sorted.sort_unstable();
    let half = valid_count.checked_div(2).unwrap_or(0);
    let upper_start = if valid_count.checked_rem(2) == Some(1) {
        half.saturating_add(1)
    } else {
        half
    };
    let lower_half = sorted.get(..half).unwrap_or(&[]);
    let upper_half = sorted.get(upper_start..).unwrap_or(&[]);

    let (Some(q1_twice), Some(q3_twice)) = (median_twice(lower_half), median_twice(upper_half))
    else {
        return OutlierFenceReport {
            valid_count,
            missing_count,
            invalid_count,
            fences: None,
            low_outliers: Vec::new(),
            high_outliers: Vec::new(),
        };
    };

    let iqr_twice = q3_twice.saturating_sub(q1_twice);
    let three_iqr_twice = iqr_twice.saturating_mul(3);
    let lower_fence_quad = q1_twice.saturating_mul(2).saturating_sub(three_iqr_twice);
    let upper_fence_quad = q3_twice.saturating_mul(2).saturating_add(three_iqr_twice);

    let mut low_outliers = Vec::new();
    let mut high_outliers = Vec::new();
    for &(idx, value) in &valid_with_idx {
        let quad = i128::from(value).saturating_mul(4);
        if quad < lower_fence_quad {
            low_outliers.push(idx);
        } else if quad > upper_fence_quad {
            high_outliers.push(idx);
        }
    }

    OutlierFenceReport {
        valid_count,
        missing_count,
        invalid_count,
        fences: Some(TukeyFences {
            q1_twice,
            q3_twice,
            iqr_twice,
            lower_fence_quad,
            upper_fence_quad,
        }),
        low_outliers,
        high_outliers,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_exact_low_and_high_outliers_with_half_integer_iqr() {
        // Sorted valid values: [1, 10, 11, 12, 13, 14, 15, 100]
        // Lower half [1, 10, 11, 12] -> Q1 = 10.5 (q1_twice = 21)
        // Upper half [13, 14, 15, 100] -> Q3 = 14.5 (q3_twice = 29)
        // IQR = 4 (iqr_twice = 8)
        // lower_quad = 42 - 24 = 18 (4.5), upper_quad = 58 + 24 = 82 (20.5)
        let obs = [
            Observation::Valid(100),
            Observation::Missing,
            Observation::Valid(12),
            Observation::Invalid,
            Observation::Valid(1),
            Observation::Valid(10),
            Observation::Valid(11),
            Observation::Valid(13),
            Observation::Valid(14),
            Observation::Valid(15),
        ];
        let report = outlier_fence_report(&obs);
        assert_eq!(report.valid_count, 8);
        assert_eq!(report.missing_count, 1);
        assert_eq!(report.invalid_count, 1);
        assert_eq!(
            report.fences,
            Some(TukeyFences {
                q1_twice: 21,
                q3_twice: 29,
                iqr_twice: 8,
                lower_fence_quad: 18,
                upper_fence_quad: 82,
            })
        );
        assert_eq!(report.low_outliers, vec![4]);
        assert_eq!(report.high_outliers, vec![0]);
    }

    #[test]
    fn handles_odd_iqr_twice_without_half_integer_truncation() {
        // Sorted valid (12 items): [-4, -3, 10, 11, 12, 13, 20, 20, 20, 20, 34, 35]
        // Lower half (6) -> Q1 = (10 + 11) / 2 = 10.5 (q1_twice = 21)
        // Upper half (6) -> Q3 = (20 + 20) / 2 = 20.0 (q3_twice = 40)
        // iqr_twice = 19 (odd!), 3 * iqr_twice = 57
        // lower_quad = 42 - 57 = -15 (-3.75): -4 (-16) is outlier, -3 (-12) is inside.
        // upper_quad = 80 + 57 = 137 (34.25): 35 (140) is outlier, 34 (136) is inside.
        let obs = [
            Observation::Valid(-4),
            Observation::Valid(-3),
            Observation::Valid(10),
            Observation::Valid(11),
            Observation::Valid(12),
            Observation::Valid(13),
            Observation::Valid(20),
            Observation::Valid(20),
            Observation::Valid(20),
            Observation::Valid(20),
            Observation::Valid(34),
            Observation::Valid(35),
        ];
        let report = outlier_fence_report(&obs);
        assert_eq!(report.low_outliers, vec![0]);
        assert_eq!(report.high_outliers, vec![11]);
    }

    #[test]
    fn handles_fewer_than_two_valid_values_and_extreme_i64_bounds() {
        let none = outlier_fence_report(&[Observation::Missing, Observation::Invalid]);
        assert_eq!(none.fences, None);
        assert_eq!(none.missing_count, 1);
        assert_eq!(none.invalid_count, 1);
        assert_eq!(none.low_outliers, []);
        assert_eq!(none.high_outliers, []);

        let one = outlier_fence_report(&[Observation::Valid(42)]);
        assert_eq!(one.valid_count, 1);
        assert_eq!(one.fences, None);

        let extreme = outlier_fence_report(&[
            Observation::Valid(i64::MIN),
            Observation::Valid(0),
            Observation::Valid(0),
            Observation::Valid(i64::MAX),
        ]);
        assert_eq!(extreme.low_outliers, []);
        assert_eq!(extreme.high_outliers, []);
        assert!(extreme.fences.is_some());
    }
}
