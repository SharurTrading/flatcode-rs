//! Exact integer EWMA and mean-absolute-deviation anomaly detector.
//!
//! ```rust
//! use app_components::ewma_anomaly_detector::EwmaAnomalyDetector;
//! type EwmaConfig = app_components::ewma_anomaly_detector::EwmaConfig;
//!
//! let config = EwmaConfig::new(3_000, 3, 30_000, 2).map_err(|_| "config")?;
//! let mut detector = EwmaAnomalyDetector::new(config);
//!
//! assert_eq!(
//!     detector.observe(100).map_err(|_| "overflow")?.status,
//!     app_components::ewma_anomaly_detector::AnomalyStatus::Warmup
//! );
//! assert_eq!(
//!     detector.observe(101).map_err(|_| "overflow")?.status,
//!     app_components::ewma_anomaly_detector::AnomalyStatus::Warmup
//! );
//! assert_eq!(
//!     detector.observe(100).map_err(|_| "overflow")?.status,
//!     app_components::ewma_anomaly_detector::AnomalyStatus::Warmup
//! );
//! assert_eq!(
//!     detector.observe(101).map_err(|_| "overflow")?.status,
//!     app_components::ewma_anomaly_detector::AnomalyStatus::Normal
//! );
//! assert!(matches!(
//!     detector.observe(150).map_err(|_| "overflow")?.status,
//!     app_components::ewma_anomaly_detector::AnomalyStatus::Anomaly { .. }
//! ));
//! Ok::<(), &str>(())
//! ```

use std::{error::Error, fmt};

const BPS_SCALE: i128 = 10_000;

/// Configuration validation errors for [`EwmaConfig::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EwmaConfigError {
    /// Smoothing factor `alpha_bps` must lie in `1..=10_000`.
    InvalidAlpha {
        /// Supplied value in basis points.
        alpha_bps: u16,
    },
    /// Warmup sample count must be at least `1`.
    ZeroWarmup,
    /// Threshold multiplier in basis points must be at least `1`.
    ZeroThreshold,
    /// Minimum noise-floor deviation must be nonnegative.
    NegativeMinDeviation {
        /// Supplied minimum deviation.
        min_deviation: i128,
    },
}

impl fmt::Display for EwmaConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidAlpha { alpha_bps } => {
                write!(f, "alpha_bps must be in 1..=10000, received {alpha_bps}")
            }
            Self::ZeroWarmup => write!(f, "warmup must be at least 1"),
            Self::ZeroThreshold => write!(f, "threshold_bps must be at least 1"),
            Self::NegativeMinDeviation { min_deviation } => {
                write!(f, "min_deviation must be >= 0, received {min_deviation}")
            }
        }
    }
}

impl Error for EwmaConfigError {}

/// Error returned when an observation cannot be scaled without `i128` overflow.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EwmaOverflowError;

impl fmt::Display for EwmaOverflowError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "EWMA fixed-point calculation overflowed i128")
    }
}

impl Error for EwmaOverflowError {}

/// Validated parameters for [`EwmaAnomalyDetector`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EwmaConfig {
    alpha_bps: u16,
    warmup: usize,
    threshold_bps: u32,
    min_deviation: i128,
}

impl EwmaConfig {
    /// Creates validated integer EWMA detector parameters.
    ///
    /// - `alpha_bps`: smoothing factor in basis points (`1..=10_000`, e.g., `2_000` = `0.2`).
    /// - `warmup`: observations evaluated before anomaly alerts activate (`>= 1`).
    /// - `threshold_bps`: deviation multiplier in basis points (`30_000` = `3.0x`).
    /// - `min_deviation`: nonnegative noise-floor deviation in input units.
    ///
    /// # Errors
    /// Returns [`EwmaConfigError`] when any bound is violated.
    pub const fn new(
        alpha_bps: u16,
        warmup: usize,
        threshold_bps: u32,
        min_deviation: i128,
    ) -> Result<Self, EwmaConfigError> {
        if alpha_bps == 0 || alpha_bps > 10_000 {
            return Err(EwmaConfigError::InvalidAlpha { alpha_bps });
        }
        if warmup == 0 {
            return Err(EwmaConfigError::ZeroWarmup);
        }
        if threshold_bps == 0 {
            return Err(EwmaConfigError::ZeroThreshold);
        }
        if min_deviation < 0 {
            return Err(EwmaConfigError::NegativeMinDeviation { min_deviation });
        }
        Ok(Self {
            alpha_bps,
            warmup,
            threshold_bps,
            min_deviation,
        })
    }

    /// Configured smoothing factor in basis points.
    #[must_use]
    pub const fn alpha_bps(self) -> u16 {
        self.alpha_bps
    }

    /// Configured warmup sample count.
    #[must_use]
    pub const fn warmup(self) -> usize {
        self.warmup
    }

    /// Configured anomaly threshold multiplier in basis points.
    #[must_use]
    pub const fn threshold_bps(self) -> u32 {
        self.threshold_bps
    }

    /// Configured nonnegative noise-floor deviation.
    #[must_use]
    pub const fn min_deviation(self) -> i128 {
        self.min_deviation
    }
}

/// Classification produced for one observed sample.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnomalyStatus {
    /// Detector has observed fewer than `warmup` samples prior to this one.
    Warmup,
    /// Deviation from the prior baseline stayed within the configured threshold.
    Normal,
    /// Deviation exceeded the configured threshold.
    Anomaly {
        /// Deviation ratio in basis points relative to `max(prior_mad, min_deviation)`,
        /// or `None` when both prior MAD and noise floor are zero.
        deviation_bps: Option<u128>,
    },
}

/// Result returned by [`EwmaAnomalyDetector::observe`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EwmaReading {
    /// Anomaly classification evaluated against the prior state.
    pub status: AnomalyStatus,
    /// Baseline mean rounded toward zero after incorporating the sample.
    pub mean: i128,
    /// Baseline mean absolute deviation rounded toward zero after incorporating the sample.
    pub mad: i128,
    /// Total samples accepted so far.
    pub count: usize,
}

/// Stateful integer EWMA + mean-absolute-deviation anomaly detector.
///
/// Each reading is evaluated against the **prior** mean and deviation before
/// state updates so a sudden spike cannot mask itself. On overflow, internal
/// state remains completely unchanged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EwmaAnomalyDetector {
    config: EwmaConfig,
    mean_scaled: i128,
    mad_scaled: i128,
    count: usize,
}

impl EwmaAnomalyDetector {
    /// Creates a fresh detector using `config`.
    #[must_use]
    pub const fn new(config: EwmaConfig) -> Self {
        Self {
            config,
            mean_scaled: 0,
            mad_scaled: 0,
            count: 0,
        }
    }

    /// Number of accepted observations.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Current baseline mean (truncated toward zero), or `None` before the first sample.
    #[must_use]
    pub const fn mean(&self) -> Option<i128> {
        if self.count == 0 {
            None
        } else {
            Some(self.mean_scaled / BPS_SCALE)
        }
    }

    /// Current baseline mean absolute deviation (truncated toward zero), or `None` before the first sample.
    #[must_use]
    pub const fn mad(&self) -> Option<i128> {
        if self.count == 0 {
            None
        } else {
            Some(self.mad_scaled / BPS_SCALE)
        }
    }

    /// Clears learned baseline state while retaining `config`.
    pub const fn reset(&mut self) {
        self.mean_scaled = 0;
        self.mad_scaled = 0;
        self.count = 0;
    }

    /// Evaluates `value` against the prior baseline and updates state atomically.
    ///
    /// # Errors
    /// Returns [`EwmaOverflowError`] without modifying state if fixed-point scaling overflows.
    pub fn observe(&mut self, value: i128) -> Result<EwmaReading, EwmaOverflowError> {
        let value_scaled = value.checked_mul(BPS_SCALE).ok_or(EwmaOverflowError)?;
        if self.count == 0 {
            self.mean_scaled = value_scaled;
            self.mad_scaled = 0;
            self.count = 1;
            return Ok(EwmaReading {
                status: AnomalyStatus::Warmup,
                mean: value,
                mad: 0,
                count: 1,
            });
        }

        let min_dev_scaled = self
            .config
            .min_deviation
            .checked_mul(BPS_SCALE)
            .ok_or(EwmaOverflowError)?;
        let abs_err = value_scaled.abs_diff(self.mean_scaled);
        let denom =
            u128::try_from(self.mad_scaled.max(min_dev_scaled)).map_err(|_| EwmaOverflowError)?;
        let status = classify(
            self.count,
            self.config.warmup,
            abs_err,
            denom,
            u128::from(self.config.threshold_bps),
        )?;

        let alpha = i128::from(self.config.alpha_bps);
        let one_minus = BPS_SCALE.checked_sub(alpha).ok_or(EwmaOverflowError)?;
        let next_mean_scaled = ewma_step(self.mean_scaled, value_scaled, alpha, one_minus)?;
        let abs_err_i128 = i128::try_from(abs_err).map_err(|_| EwmaOverflowError)?;
        let next_mad_scaled = ewma_step(self.mad_scaled, abs_err_i128, alpha, one_minus)?;
        let next_count = self.count.saturating_add(1);

        self.mean_scaled = next_mean_scaled;
        self.mad_scaled = next_mad_scaled;
        self.count = next_count;

        Ok(EwmaReading {
            status,
            mean: next_mean_scaled / BPS_SCALE,
            mad: next_mad_scaled / BPS_SCALE,
            count: next_count,
        })
    }
}

fn classify(
    prior_count: usize,
    warmup: usize,
    abs_err: u128,
    denom: u128,
    threshold_bps: u128,
) -> Result<AnomalyStatus, EwmaOverflowError> {
    if prior_count < warmup {
        return Ok(AnomalyStatus::Warmup);
    }
    if abs_err == 0 {
        return Ok(AnomalyStatus::Normal);
    }
    if denom == 0 {
        return Ok(AnomalyStatus::Anomaly {
            deviation_bps: None,
        });
    }
    let lhs = abs_err.checked_mul(10_000).ok_or(EwmaOverflowError)?;
    let rhs = denom.checked_mul(threshold_bps).ok_or(EwmaOverflowError)?;
    if lhs > rhs {
        Ok(AnomalyStatus::Anomaly {
            deviation_bps: lhs.checked_div(denom),
        })
    } else {
        Ok(AnomalyStatus::Normal)
    }
}

fn ewma_step(
    prior: i128,
    sample: i128,
    alpha: i128,
    one_minus: i128,
) -> Result<i128, EwmaOverflowError> {
    let weighted_sample = sample.checked_mul(alpha).ok_or(EwmaOverflowError)?;
    let weighted_prior = prior.checked_mul(one_minus).ok_or(EwmaOverflowError)?;
    let sum = weighted_sample
        .checked_add(weighted_prior)
        .ok_or(EwmaOverflowError)?;
    Ok(sum / BPS_SCALE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_config_bounds() {
        assert_eq!(
            EwmaConfig::new(0, 3, 30_000, 0),
            Err(EwmaConfigError::InvalidAlpha { alpha_bps: 0 })
        );
        assert_eq!(
            EwmaConfig::new(10_001, 3, 30_000, 0),
            Err(EwmaConfigError::InvalidAlpha { alpha_bps: 10_001 })
        );
        assert_eq!(
            EwmaConfig::new(2_000, 0, 30_000, 0),
            Err(EwmaConfigError::ZeroWarmup)
        );
        assert_eq!(
            EwmaConfig::new(2_000, 3, 0, 0),
            Err(EwmaConfigError::ZeroThreshold)
        );
        assert_eq!(
            EwmaConfig::new(2_000, 3, 30_000, -1),
            Err(EwmaConfigError::NegativeMinDeviation { min_deviation: -1 })
        );
    }

    #[test]
    fn flags_zero_floor_jumps_and_respects_noise_floor() {
        let exact = EwmaConfig::new(5_000, 2, 20_000, 0).unwrap();
        let mut d_exact = EwmaAnomalyDetector::new(exact);
        assert_eq!(d_exact.observe(50).unwrap().status, AnomalyStatus::Warmup);
        assert_eq!(d_exact.observe(50).unwrap().status, AnomalyStatus::Warmup);
        assert_eq!(d_exact.observe(50).unwrap().status, AnomalyStatus::Normal);
        assert_eq!(
            d_exact.observe(51).unwrap().status,
            AnomalyStatus::Anomaly {
                deviation_bps: None
            }
        );

        let noisy = EwmaConfig::new(2_500, 2, 30_000, 5).unwrap();
        let mut d_noisy = EwmaAnomalyDetector::new(noisy);
        assert_eq!(d_noisy.observe(50).unwrap().status, AnomalyStatus::Warmup);
        assert_eq!(d_noisy.observe(50).unwrap().status, AnomalyStatus::Warmup);
        assert_eq!(d_noisy.observe(60).unwrap().status, AnomalyStatus::Normal);
        assert_eq!(
            d_noisy.observe(80).unwrap().status,
            AnomalyStatus::Anomaly {
                deviation_bps: Some(55_000)
            }
        );
    }

    #[test]
    fn overflow_preserves_state_and_reset_clears_baseline() {
        let config = EwmaConfig::new(5_000, 1, 20_000, 1).unwrap();
        let mut detector = EwmaAnomalyDetector::new(config);
        assert_eq!(detector.mean(), None);
        assert_eq!(detector.mad(), None);
        assert_eq!(detector.observe(42).unwrap().count, 1);

        assert_eq!(detector.observe(i128::MAX), Err(EwmaOverflowError));
        assert_eq!(detector.count(), 1);
        assert_eq!(detector.mean(), Some(42));
        assert_eq!(detector.mad(), Some(0));

        detector.reset();
        assert_eq!(detector.count(), 0);
        assert_eq!(detector.mean(), None);
        assert_eq!(detector.observe(-10).unwrap().status, AnomalyStatus::Warmup);
    }
}
