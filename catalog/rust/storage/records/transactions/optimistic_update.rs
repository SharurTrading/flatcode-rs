//! Retry a read-modify-swap update until it wins or attempts run out.

use std::fmt;

/// Updater configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroMaxAttempts;

impl fmt::Display for ZeroMaxAttempts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("max attempts must be positive")
    }
}

impl std::error::Error for ZeroMaxAttempts {}

/// Outcome of a successful optimistic update.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateOutcome<T> {
    /// The new value the successful swap installed.
    pub value: T,
    /// Number of attempts used, counting the successful one.
    pub attempts: usize,
}

/// An optimistic update failed.
#[derive(Debug, PartialEq, Eq)]
pub enum OptimisticError<E> {
    /// Every attempt lost the swap to a concurrent change.
    AttemptsExhausted {
        /// Number of attempts made.
        attempts: usize,
    },
    /// The caller's read or swap returned an error.
    Inner(E),
}

impl<E: fmt::Display> fmt::Display for OptimisticError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AttemptsExhausted { attempts } => {
                write!(formatter, "optimistic update exhausted {attempts} attempts")
            }
            Self::Inner(error) => write!(formatter, "optimistic update failed: {error}"),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for OptimisticError<E> {}

/// Runs read-modify-swap updates with a bounded retry count.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OptimisticUpdater {
    max_attempts: usize,
}

impl OptimisticUpdater {
    /// Create an updater allowing at most `max_attempts` attempts.
    ///
    /// # Errors
    /// Returns an error if `max_attempts` is zero.
    pub const fn new(max_attempts: usize) -> Result<Self, ZeroMaxAttempts> {
        if max_attempts == 0 {
            return Err(ZeroMaxAttempts);
        }
        Ok(Self { max_attempts })
    }

    /// Return the maximum number of attempts per run.
    #[must_use]
    pub const fn max_attempts(self) -> usize {
        self.max_attempts
    }

    /// Run the update loop.
    ///
    /// Each attempt calls `read` for the current value and its version,
    /// computes a candidate with `update`, then calls
    /// `swap(&current, &candidate, version)`, which returns whether the
    /// candidate was installed. A lost swap retries from a fresh `read`
    /// until the attempt budget is spent.
    ///
    /// # Errors
    /// Returns `OptimisticError::Inner` as soon as `read` or `swap`
    /// fails, without further attempts, and
    /// `OptimisticError::AttemptsExhausted` when every swap lost.
    pub fn run<T, E, Read, Update, Swap>(
        self,
        mut read: Read,
        mut update: Update,
        mut swap: Swap,
    ) -> Result<UpdateOutcome<T>, OptimisticError<E>>
    where
        Read: FnMut() -> Result<(T, u64), E>,
        Update: FnMut(&T) -> T,
        Swap: FnMut(&T, &T, u64) -> Result<bool, E>,
    {
        let mut attempts = 0_usize;
        while attempts < self.max_attempts {
            attempts = attempts.saturating_add(1);
            let (value, version) = read().map_err(OptimisticError::Inner)?;
            let candidate = update(&value);
            if swap(&value, &candidate, version).map_err(OptimisticError::Inner)? {
                return Ok(UpdateOutcome {
                    value: candidate,
                    attempts,
                });
            }
        }
        Err(OptimisticError::AttemptsExhausted { attempts })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn rejects_zero_max_attempts() {
        assert!(matches!(OptimisticUpdater::new(0), Err(ZeroMaxAttempts)));
        let updater = OptimisticUpdater::new(3).expect("positive attempts");
        assert_eq!(updater.max_attempts(), 3);
    }

    #[test]
    fn succeeds_on_first_attempt() {
        let updater = OptimisticUpdater::new(3).expect("valid updater");
        let outcome: UpdateOutcome<u32> = updater
            .run(
                || Ok((10_u32, 1_u64)),
                |value| *value + 5,
                |current, candidate, version| {
                    assert_eq!(*current, 10);
                    assert_eq!(*candidate, 15);
                    assert_eq!(version, 1);
                    Ok::<bool, String>(true)
                },
            )
            .expect("first swap wins");
        assert_eq!(outcome.value, 15);
        assert_eq!(outcome.attempts, 1);
    }

    #[test]
    fn succeeds_after_two_conflicts_with_fresh_reads() {
        let updater = OptimisticUpdater::new(5).expect("valid updater");
        let reads = Cell::new(0_u64);
        let swaps = Cell::new(0_usize);
        let outcome: UpdateOutcome<u64> = updater
            .run(
                || {
                    let version = reads.get();
                    reads.set(version + 1);
                    Ok((version * 10, version))
                },
                |value| *value + 1,
                |_current, _candidate, _version| {
                    let seen = swaps.get();
                    swaps.set(seen + 1);
                    Ok::<bool, String>(seen >= 2)
                },
            )
            .expect("third swap wins");
        assert_eq!(outcome.attempts, 3);
        assert_eq!(outcome.value, 21);
        assert_eq!(reads.get(), 3);
        assert_eq!(swaps.get(), 3);
    }

    #[test]
    fn exhausts_attempts_when_every_swap_loses() {
        let updater = OptimisticUpdater::new(2).expect("valid updater");
        let swaps = Cell::new(0_usize);
        let error: OptimisticError<String> = updater
            .run(
                || Ok((7_u32, 1_u64)),
                |value| *value + 1,
                |_current, _candidate, _version| {
                    swaps.set(swaps.get() + 1);
                    Ok::<bool, String>(false)
                },
            )
            .expect_err("all swaps lose");
        assert_eq!(error, OptimisticError::AttemptsExhausted { attempts: 2 });
        assert_eq!(swaps.get(), 2);
    }

    #[test]
    fn read_error_propagates_without_calling_swap() {
        let updater = OptimisticUpdater::new(3).expect("valid updater");
        let swaps = Cell::new(0_usize);
        let error: OptimisticError<String> = updater
            .run(
                || Err(String::from("read failed")),
                |value: &u32| *value + 1,
                |_current, _candidate, _version| {
                    swaps.set(swaps.get() + 1);
                    Ok::<bool, String>(true)
                },
            )
            .expect_err("read fails");
        assert_eq!(error, OptimisticError::Inner(String::from("read failed")));
        assert_eq!(swaps.get(), 0);
    }

    #[test]
    fn swap_error_propagates_without_retry() {
        let updater = OptimisticUpdater::new(3).expect("valid updater");
        let reads = Cell::new(0_usize);
        let error: OptimisticError<String> = updater
            .run(
                || {
                    reads.set(reads.get() + 1);
                    Ok((1_u32, 9_u64))
                },
                |value| *value + 1,
                |_current, _candidate, _version| Err(String::from("swap failed")),
            )
            .expect_err("swap fails");
        assert_eq!(error, OptimisticError::Inner(String::from("swap failed")));
        assert_eq!(reads.get(), 1);
    }

    #[test]
    fn single_attempt_budget_allows_exactly_one_try() {
        let updater = OptimisticUpdater::new(1).expect("valid updater");
        let outcome: UpdateOutcome<u32> = updater
            .run(
                || Ok((0_u32, 0_u64)),
                |value| *value + 1,
                |_current, _candidate, _version| Ok::<bool, String>(true),
            )
            .expect("only try wins");
        assert_eq!(outcome.attempts, 1);
        let error: OptimisticError<String> = updater
            .run(
                || Ok((0_u32, 0_u64)),
                |value| *value + 1,
                |_current, _candidate, _version| Ok::<bool, String>(false),
            )
            .expect_err("only try loses");
        assert_eq!(error, OptimisticError::AttemptsExhausted { attempts: 1 });
    }
}
