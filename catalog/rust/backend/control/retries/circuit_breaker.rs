//! Sequential circuit breaker with an elapsed-time recovery policy.

use std::fmt;

/// Invalid circuit breaker configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CircuitConfigError {
    /// The consecutive failure threshold must be positive.
    ZeroThreshold,
    /// The open circuit cooldown must be positive.
    ZeroCooldown,
}

impl fmt::Display for CircuitConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroThreshold => formatter.write_str("failure threshold must be positive"),
            Self::ZeroCooldown => formatter.write_str("circuit cooldown must be positive"),
        }
    }
}

impl std::error::Error for CircuitConfigError {}

/// A rejected admission or failed operation.
#[derive(Debug, PartialEq, Eq)]
pub enum CircuitError<E> {
    /// The requested call was rejected during a cooldown.
    Open {
        /// Ticks until another call can probe recovery.
        retry_after_ticks: u64,
    },
    /// The supplied time precedes the last observed time.
    ClockMovedBackward,
    /// The underlying operation failed with this error.
    Operation(E),
}

impl<E: fmt::Display> fmt::Display for CircuitError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Open { retry_after_ticks } => {
                write!(formatter, "circuit open for {retry_after_ticks} ticks")
            }
            Self::ClockMovedBackward => formatter.write_str("circuit clock moved backward"),
            Self::Operation(error) => write!(formatter, "circuit operation failed: {error}"),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for CircuitError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Operation(error) => Some(error),
            Self::Open { .. } | Self::ClockMovedBackward => None,
        }
    }
}

#[derive(Debug)]
enum State {
    Closed { consecutive_failures: u32 },
    Open { opened_at: u64 },
}

/// A breaker that opens after a configured number of consecutive failures.
///
/// Calls execute synchronously through exclusive mutable access. A success
/// clears the failure count. When the cooldown elapses, the next call is a
/// recovery probe: success closes the circuit and failure starts a new cooldown.
/// The caller supplies nondecreasing clock ticks at call admission.
/// A cooldown starts at the admission time of the failing call, so time spent
/// executing that call counts toward the cooldown.
/// Operations must report failures by returning `Err`. Panics are not classified
/// as results. The breaker has no persistent or distributed state.
///
/// ```
/// use app_components::circuit_breaker::{CircuitBreaker, CircuitError};
/// let mut breaker = CircuitBreaker::new(1, 10)?;
/// let mut fail = || Err::<(), _>("failure");
/// let mut recover = || Ok::<_, &str>(());
/// assert_eq!(breaker.call(0, &mut fail), Err(CircuitError::Operation("failure")));
/// assert_eq!(breaker.call(9, &mut recover), Err(CircuitError::Open { retry_after_ticks: 1 }));
/// assert_eq!(breaker.call(10, &mut recover), Ok(()));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct CircuitBreaker {
    failure_threshold: u32,
    cooldown_ticks: u64,
    last_observed_tick: Option<u64>,
    state: State,
}

impl CircuitBreaker {
    /// Creates a closed breaker with a positive failure threshold and cooldown.
    ///
    /// # Errors
    /// Returns an error if either the threshold or cooldown is zero.
    pub fn new(failure_threshold: u32, cooldown_ticks: u64) -> Result<Self, CircuitConfigError> {
        if failure_threshold == 0 {
            return Err(CircuitConfigError::ZeroThreshold);
        }
        if cooldown_ticks == 0 {
            return Err(CircuitConfigError::ZeroCooldown);
        }
        Ok(Self {
            failure_threshold,
            cooldown_ticks,
            last_observed_tick: None,
            state: State::Closed {
                consecutive_failures: 0,
            },
        })
    }

    /// Executes an operation if admitted and records its outcome.
    ///
    /// A rejected call never invokes the operation. A call at the exact cooldown
    /// boundary is admitted as a probe. An open rejection still advances the
    /// last observed time.
    ///
    /// # Errors
    /// Returns an error if time regresses, the circuit is cooling down, or
    /// the operation returns an error. Clock regression leaves state unchanged.
    pub fn call<T, E>(
        &mut self,
        now_tick: u64,
        operation: &mut impl FnMut() -> Result<T, E>,
    ) -> Result<T, CircuitError<E>> {
        if self
            .last_observed_tick
            .is_some_and(|last_tick| now_tick < last_tick)
        {
            return Err(CircuitError::ClockMovedBackward);
        }
        self.last_observed_tick = Some(now_tick);
        let failures = match self.state {
            State::Closed {
                consecutive_failures,
            } => consecutive_failures.saturating_add(1),
            State::Open { opened_at } => {
                let elapsed_ticks = now_tick.saturating_sub(opened_at);
                if elapsed_ticks < self.cooldown_ticks {
                    return Err(CircuitError::Open {
                        retry_after_ticks: self.cooldown_ticks.saturating_sub(elapsed_ticks),
                    });
                }
                self.failure_threshold
            }
        };
        match operation() {
            Ok(value) => {
                self.state = State::Closed {
                    consecutive_failures: 0,
                };
                Ok(value)
            }
            Err(error) => {
                self.state = if failures >= self.failure_threshold {
                    State::Open {
                        opened_at: now_tick,
                    }
                } else {
                    State::Closed {
                        consecutive_failures: failures,
                    }
                };
                Err(CircuitError::Operation(error))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn rejects_zero_threshold_or_cooldown() {
        assert!(matches!(
            CircuitBreaker::new(0, 10),
            Err(CircuitConfigError::ZeroThreshold)
        ));
        assert!(matches!(
            CircuitBreaker::new(2, 0),
            Err(CircuitConfigError::ZeroCooldown)
        ));
    }

    #[test]
    fn opens_after_consecutive_failures_and_closes_after_recovery() {
        let mut breaker =
            CircuitBreaker::new(2, 10).expect("positive failure threshold and cooldown");
        let mut fail = || Err::<(), _>("failed");
        let calls = Cell::new(0u32);
        let mut pass = || {
            calls.set(calls.get().saturating_add(1));
            Ok::<_, &str>(())
        };
        assert_eq!(
            breaker.call(0, &mut fail),
            Err(CircuitError::Operation("failed"))
        );
        assert_eq!(breaker.call(1, &mut pass), Ok(()));
        assert_eq!(
            breaker.call(2, &mut fail),
            Err(CircuitError::Operation("failed"))
        );
        assert_eq!(
            breaker.call(3, &mut fail),
            Err(CircuitError::Operation("failed"))
        );
        assert_eq!(
            breaker.call(3, &mut pass),
            Err(CircuitError::Open {
                retry_after_ticks: 10
            })
        );
        assert_eq!(
            breaker.call(12, &mut pass),
            Err(CircuitError::Open {
                retry_after_ticks: 1
            })
        );
        assert_eq!(
            breaker.call(11, &mut pass),
            Err(CircuitError::ClockMovedBackward)
        );
        assert_eq!(calls.get(), 1);
        assert_eq!(
            breaker.call(13, &mut fail),
            Err(CircuitError::Operation("failed"))
        );
        assert_eq!(
            breaker.call(22, &mut pass),
            Err(CircuitError::Open {
                retry_after_ticks: 1
            })
        );
        assert_eq!(breaker.call(23, &mut pass), Ok(()));
        assert_eq!(calls.get(), 2);
        assert_eq!(
            breaker.call(23, &mut fail),
            Err(CircuitError::Operation("failed"))
        );
        assert_eq!(breaker.call(23, &mut pass), Ok(()));
        assert_eq!(calls.get(), 3);
    }

    #[test]
    fn maximum_cooldown_does_not_overflow() {
        let mut fail = || Err::<(), _>("failed");
        let mut pass = || Ok::<_, &str>(());
        let mut extreme =
            CircuitBreaker::new(1, u64::MAX).expect("positive failure threshold and cooldown");
        assert_eq!(
            extreme.call(u64::MAX, &mut fail),
            Err(CircuitError::Operation("failed"))
        );
        assert_eq!(
            extreme.call(u64::MAX, &mut pass),
            Err(CircuitError::Open {
                retry_after_ticks: u64::MAX
            })
        );
        let mut boundary =
            CircuitBreaker::new(1, u64::MAX).expect("positive failure threshold and cooldown");
        assert_eq!(
            boundary.call(0, &mut fail),
            Err(CircuitError::Operation("failed"))
        );
        assert_eq!(boundary.call(u64::MAX, &mut pass), Ok(()));
    }
}
