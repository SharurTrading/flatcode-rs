//! Scale a worker pool up at once and down only after a calm stretch.

use std::{cmp::Ordering, fmt};

/// Why a pool scaler configuration was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolScalerConfigError {
    /// The minimum worker count is zero.
    ZeroMinWorkers,
    /// The minimum worker count exceeds the maximum.
    MinAboveMax {
        /// Rejected minimum worker count.
        min_workers: usize,
        /// Rejected maximum worker count.
        max_workers: usize,
    },
    /// Each worker must be able to hold at least one queued item.
    ZeroPerWorkerQueueCapacity,
}

impl fmt::Display for PoolScalerConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroMinWorkers => formatter.write_str("minimum workers must be at least one"),
            Self::MinAboveMax {
                min_workers,
                max_workers,
            } => write!(
                formatter,
                "minimum workers {min_workers} exceeds maximum {max_workers}"
            ),
            Self::ZeroPerWorkerQueueCapacity => {
                formatter.write_str("per-worker queue capacity must be at least one")
            }
        }
    }
}

impl std::error::Error for PoolScalerConfigError {}

/// What the pool should do after one queue-depth observation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScaleDecision {
    /// Keep the current worker count.
    Keep {
        /// Worker count to run until the next observation.
        workers: usize,
    },
    /// Resize the pool to this worker count.
    ScaleTo(usize),
}

/// Decides a worker-pool size from observed queue depth in caller ticks.
///
/// The desired size is the queue depth divided by the per-worker queue
/// capacity, rounded up and clamped to the configured range. Growing is
/// immediate, because queued work is already waiting. Shrinking waits:
/// only when the desired size has stayed below the current size for the
/// full calm stretch does the pool drop, and any observation at or above
/// the current size restarts that stretch, so a brief dip between bursts
/// does not thrash the pool. Ticks are caller-supplied and expected to be
/// nondecreasing; a backward tick simply reads as no calm time elapsed.
#[derive(Debug)]
pub struct PoolScaler {
    min_workers: usize,
    max_workers: usize,
    per_worker_queue_capacity: usize,
    calm_ticks_to_shrink: u64,
    current_workers: usize,
    below_since_tick: Option<u64>,
}

impl PoolScaler {
    /// Creates a scaler running at `min_workers`.
    ///
    /// A `calm_ticks_to_shrink` of zero shrinks as immediately as it
    /// grows.
    ///
    /// # Errors
    /// Returns [`PoolScalerConfigError`] when the minimum is zero or
    /// above the maximum, or the per-worker queue capacity is zero.
    pub fn new(
        min_workers: usize,
        max_workers: usize,
        per_worker_queue_capacity: usize,
        calm_ticks_to_shrink: u64,
    ) -> Result<Self, PoolScalerConfigError> {
        if min_workers == 0 {
            return Err(PoolScalerConfigError::ZeroMinWorkers);
        }
        if min_workers > max_workers {
            return Err(PoolScalerConfigError::MinAboveMax {
                min_workers,
                max_workers,
            });
        }
        if per_worker_queue_capacity == 0 {
            return Err(PoolScalerConfigError::ZeroPerWorkerQueueCapacity);
        }
        Ok(Self {
            min_workers,
            max_workers,
            per_worker_queue_capacity,
            calm_ticks_to_shrink,
            current_workers: min_workers,
            below_since_tick: None,
        })
    }

    /// Folds one queue-depth observation into a scaling decision.
    pub fn observe(&mut self, queue_depth: usize, now_tick: u64) -> ScaleDecision {
        let desired = queue_depth
            .div_ceil(self.per_worker_queue_capacity)
            .clamp(self.min_workers, self.max_workers);
        match desired.cmp(&self.current_workers) {
            Ordering::Greater => {
                self.current_workers = desired;
                self.below_since_tick = None;
                ScaleDecision::ScaleTo(desired)
            }
            Ordering::Less => {
                let below_since = *self.below_since_tick.get_or_insert(now_tick);
                if now_tick.saturating_sub(below_since) >= self.calm_ticks_to_shrink {
                    self.current_workers = desired;
                    self.below_since_tick = None;
                    ScaleDecision::ScaleTo(desired)
                } else {
                    ScaleDecision::Keep {
                        workers: self.current_workers,
                    }
                }
            }
            Ordering::Equal => {
                self.below_since_tick = None;
                ScaleDecision::Keep {
                    workers: self.current_workers,
                }
            }
        }
    }

    /// Returns the worker count the last decision left in force.
    #[must_use]
    pub const fn current_workers(&self) -> usize {
        self.current_workers
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scaler() -> PoolScaler {
        PoolScaler::new(1, 8, 10, 100).expect("valid scaler configuration")
    }

    #[test]
    fn new_rejects_each_invalid_configuration() {
        assert_eq!(
            PoolScaler::new(0, 8, 10, 100).expect_err("zero minimum"),
            PoolScalerConfigError::ZeroMinWorkers
        );
        assert_eq!(
            PoolScaler::new(9, 8, 10, 100).expect_err("minimum above maximum"),
            PoolScalerConfigError::MinAboveMax {
                min_workers: 9,
                max_workers: 8
            }
        );
        assert_eq!(
            PoolScaler::new(1, 8, 0, 100).expect_err("zero per-worker capacity"),
            PoolScalerConfigError::ZeroPerWorkerQueueCapacity
        );
    }

    #[test]
    fn empty_queue_keeps_the_minimum_worker_count() {
        let mut scaler = PoolScaler::new(2, 8, 10, 100).expect("valid scaler configuration");
        assert_eq!(scaler.current_workers(), 2);
        assert_eq!(scaler.observe(0, 50), ScaleDecision::Keep { workers: 2 });
        assert_eq!(scaler.current_workers(), 2);
    }

    #[test]
    fn growth_is_immediate_and_rounds_the_last_worker_up() {
        let mut scaler = scaler();
        // 21 queued items at 10 per worker need 3 workers at once.
        assert_eq!(scaler.observe(21, 0), ScaleDecision::ScaleTo(3));
        assert_eq!(scaler.current_workers(), 3);
        assert_eq!(scaler.observe(30, 1), ScaleDecision::Keep { workers: 3 });
    }

    #[test]
    fn growth_is_clamped_at_the_maximum() {
        let mut scaler = scaler();
        assert_eq!(scaler.observe(10_000, 0), ScaleDecision::ScaleTo(8));
        assert_eq!(scaler.current_workers(), 8);
    }

    #[test]
    fn shrink_waits_for_the_full_calm_stretch() {
        let mut scaler = scaler();
        assert_eq!(scaler.observe(40, 0), ScaleDecision::ScaleTo(4));
        // Calm stretch starts at tick 10 and needs 100 ticks below 4.
        assert_eq!(scaler.observe(0, 10), ScaleDecision::Keep { workers: 4 });
        assert_eq!(scaler.observe(5, 109), ScaleDecision::Keep { workers: 4 });
        assert_eq!(scaler.observe(5, 110), ScaleDecision::ScaleTo(1));
        assert_eq!(scaler.current_workers(), 1);
    }

    #[test]
    fn a_spike_during_calm_restarts_the_shrink_wait() {
        let mut scaler = scaler();
        assert_eq!(scaler.observe(40, 0), ScaleDecision::ScaleTo(4));
        assert_eq!(scaler.observe(0, 10), ScaleDecision::Keep { workers: 4 });
        // Back at capacity by tick 90: the calm stretch restarts later.
        assert_eq!(scaler.observe(40, 90), ScaleDecision::Keep { workers: 4 });
        assert_eq!(scaler.observe(0, 95), ScaleDecision::Keep { workers: 4 });
        assert_eq!(scaler.observe(0, 150), ScaleDecision::Keep { workers: 4 });
        assert_eq!(scaler.observe(0, 195), ScaleDecision::ScaleTo(1));
    }

    #[test]
    fn shrink_never_goes_below_the_minimum() {
        let mut scaler = PoolScaler::new(3, 8, 10, 10).expect("valid scaler configuration");
        assert_eq!(scaler.observe(80, 0), ScaleDecision::ScaleTo(8));
        assert_eq!(scaler.observe(0, 1), ScaleDecision::Keep { workers: 8 });
        assert_eq!(scaler.observe(0, 11), ScaleDecision::ScaleTo(3));
        assert_eq!(scaler.current_workers(), 3);
    }

    #[test]
    fn zero_calm_ticks_shrinks_immediately() {
        let mut scaler = PoolScaler::new(1, 8, 10, 0).expect("valid scaler configuration");
        assert_eq!(scaler.observe(40, 0), ScaleDecision::ScaleTo(4));
        assert_eq!(scaler.observe(10, 1), ScaleDecision::ScaleTo(1));
        assert_eq!(scaler.current_workers(), 1);
    }
}
