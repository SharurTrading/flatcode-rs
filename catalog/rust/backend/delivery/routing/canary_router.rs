//! Sticky canary routing by key hash and a basis-point threshold.

use std::fmt;

/// Why a canary share was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CanaryConfigError {
    /// The share exceeds 10,000 basis points (100 percent).
    BasisPointsTooHigh {
        /// Rejected canary share in basis points.
        canary_bp: u32,
    },
}

impl fmt::Display for CanaryConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BasisPointsTooHigh { canary_bp } => write!(
                formatter,
                "canary share {canary_bp} basis points exceeds 10000"
            ),
        }
    }
}

impl std::error::Error for CanaryConfigError {}

/// Which variant a key routes to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The established variant.
    Stable,
    /// The variant being rolled out.
    Canary,
}

/// Returns whether `hash` falls in the canary share of `canary_bp`.
///
/// The hash is reduced to one of 10,000 buckets and routes to canary when
/// its bucket lies below the share, so the same hash always routes the
/// same way for a given share. A share above 10,000 is clamped to 100
/// percent by this free function; [`CanaryRouter`] rejects it instead.
#[must_use]
pub const fn canary_for_hash(hash: u64, canary_bp: u32) -> bool {
    let clamped_bp = if canary_bp > 10_000 {
        10_000
    } else {
        canary_bp
    };
    hash.rem_euclid(10_000) < clamped_bp as u64
}

/// Routes keys to stable or canary by hash bucket and a live share.
///
/// Raising the share only adds canary keys: every bucket below the old
/// threshold stays below the new one, so a key that reached canary keeps
/// reaching it while the share never drops below its bucket. Lowering the
/// share is therefore the rollback path, and it moves exactly the keys
/// whose buckets fall at or above the new threshold back to stable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CanaryRouter {
    canary_bp: u32,
}

impl CanaryRouter {
    /// Creates a router sending `canary_bp` of every 10,000 buckets to
    /// canary.
    ///
    /// # Errors
    /// Returns [`CanaryConfigError`] when `canary_bp` exceeds 10,000.
    pub const fn new(canary_bp: u32) -> Result<Self, CanaryConfigError> {
        if canary_bp > 10_000 {
            return Err(CanaryConfigError::BasisPointsTooHigh { canary_bp });
        }
        Ok(Self { canary_bp })
    }

    /// Routes one key hash to stable or canary under the current share.
    #[must_use]
    pub const fn route(self, key_hash: u64) -> Route {
        if canary_for_hash(key_hash, self.canary_bp) {
            Route::Canary
        } else {
            Route::Stable
        }
    }

    /// Replaces the canary share, returning the previous share.
    ///
    /// # Errors
    /// Returns [`CanaryConfigError`] and keeps the current share when
    /// `canary_bp` exceeds 10,000.
    pub const fn set_canary_bp(&mut self, canary_bp: u32) -> Result<u32, CanaryConfigError> {
        if canary_bp > 10_000 {
            return Err(CanaryConfigError::BasisPointsTooHigh { canary_bp });
        }
        let previous = self.canary_bp;
        self.canary_bp = canary_bp;
        Ok(previous)
    }

    /// Returns the current canary share in basis points.
    #[must_use]
    pub const fn canary_bp(self) -> u32 {
        self.canary_bp
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_hash_always_routes_the_same_way() {
        let router = CanaryRouter::new(2_500).expect("share within range");
        for hash in [0_u64, 1, 2_499, 2_500, 9_999, 12_345, u64::MAX] {
            assert_eq!(router.route(hash), router.route(hash));
        }
        assert_eq!(router.route(1), Route::Canary);
        assert_eq!(router.route(9_999), Route::Stable);
    }

    #[test]
    fn zero_share_routes_everything_to_stable() {
        let router = CanaryRouter::new(0).expect("share within range");
        for hash in 0..500_u64 {
            assert_eq!(router.route(hash), Route::Stable);
        }
        assert!(!canary_for_hash(0, 0));
    }

    #[test]
    fn full_share_routes_everything_to_canary() {
        let router = CanaryRouter::new(10_000).expect("share within range");
        for hash in 0..500_u64 {
            assert_eq!(router.route(hash), Route::Canary);
        }
        // The free function clamps an oversized share to the same result.
        assert!(canary_for_hash(9_999, 20_000));
    }

    #[test]
    fn bucket_at_the_threshold_is_stable_and_below_it_is_canary() {
        assert!(canary_for_hash(99, 100));
        assert!(!canary_for_hash(100, 100));
        // Hashes wrap into 10,000 buckets, so 10_099 lands in bucket 99.
        assert!(canary_for_hash(10_099, 100));
        assert!(!canary_for_hash(10_100, 100));
    }

    #[test]
    fn raising_the_share_only_adds_canary_keys() {
        let mut router = CanaryRouter::new(1_000).expect("share within range");
        let before: Vec<u64> = (0..2_000_u64)
            .filter(|hash| router.route(*hash) == Route::Canary)
            .collect();
        assert_eq!(router.set_canary_bp(1_500), Ok(1_000));
        for hash in before {
            assert_eq!(router.route(hash), Route::Canary);
        }
        assert_eq!(router.route(1_499), Route::Canary);
        assert_eq!(router.canary_bp(), 1_500);
    }

    #[test]
    fn lowering_the_share_moves_buckets_above_it_back_to_stable() {
        let mut router = CanaryRouter::new(1_500).expect("share within range");
        assert_eq!(router.route(1_200), Route::Canary);
        assert_eq!(router.set_canary_bp(1_000), Ok(1_500));
        assert_eq!(router.route(1_200), Route::Stable);
        assert_eq!(router.route(999), Route::Canary);
    }

    #[test]
    fn oversized_share_is_rejected_without_changing_the_router() {
        assert_eq!(
            CanaryRouter::new(10_001).expect_err("share above 100 percent"),
            CanaryConfigError::BasisPointsTooHigh { canary_bp: 10_001 }
        );
        let mut router = CanaryRouter::new(500).expect("share within range");
        assert_eq!(
            router
                .set_canary_bp(10_001)
                .expect_err("share above 100 percent"),
            CanaryConfigError::BasisPointsTooHigh { canary_bp: 10_001 }
        );
        assert_eq!(router.canary_bp(), 500);
    }
}
