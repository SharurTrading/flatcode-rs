//! Build a validated batch-limits configuration requiring at least one finite item or byte bound.

use std::num::NonZeroUsize;

/// Neither a count nor a byte limit was set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingLimit;

/// Which configured batch bound was exceeded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchLimitExceeded {
    /// Too many items.
    Items {
        /// Declared count.
        actual: usize,
        /// Maximum allowed count.
        maximum: usize,
    },
    /// Too many encoded bytes.
    Bytes {
        /// Declared byte count.
        actual: usize,
        /// Maximum allowed byte count.
        maximum: usize,
    },
}

/// Validated count and byte limits with at least one bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatchLimits {
    max_items: Option<NonZeroUsize>,
    max_bytes: Option<NonZeroUsize>,
}

/// Builder whose intermediate state may omit all limits.
#[derive(Default)]
pub struct BatchLimitsBuilder {
    max_items: Option<NonZeroUsize>,
    max_bytes: Option<NonZeroUsize>,
}

impl BatchLimitsBuilder {
    /// Constrain batch item count.
    pub fn max_items(&mut self, maximum: NonZeroUsize) -> &mut Self {
        self.max_items = Some(maximum);
        self
    }

    /// Constrain batch encoded byte size.
    pub fn max_bytes(&mut self, maximum: NonZeroUsize) -> &mut Self {
        self.max_bytes = Some(maximum);
        self
    }

    /// Validate and construct a bounded configuration.
    ///
    /// # Errors
    /// At least one finite bound is required.
    pub fn build(&self) -> Result<BatchLimits, MissingLimit> {
        if self.max_items.is_none() && self.max_bytes.is_none() {
            return Err(MissingLimit);
        }
        Ok(BatchLimits {
            max_items: self.max_items,
            max_bytes: self.max_bytes,
        })
    }
}

impl BatchLimits {
    /// Start configuring explicit batch bounds.
    #[must_use]
    pub fn builder() -> BatchLimitsBuilder {
        BatchLimitsBuilder::default()
    }

    /// Check item and byte counts against every configured limit.
    ///
    /// # Errors
    /// Reports the exceeded item or byte ceiling.
    pub fn check(&self, items: usize, bytes: usize) -> Result<(), BatchLimitExceeded> {
        if let Some(maximum) = self.max_items
            && items > maximum.get()
        {
            return Err(BatchLimitExceeded::Items {
                actual: items,
                maximum: maximum.get(),
            });
        }
        if let Some(maximum) = self.max_bytes
            && bytes > maximum.get()
        {
            return Err(BatchLimitExceeded::Bytes {
                actual: bytes,
                maximum: maximum.get(),
            });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unbounded_configuration() {
        assert_eq!(BatchLimits::builder().build(), Err(MissingLimit));
    }

    #[test]
    fn enforces_independent_limits_inclusively() {
        let limits = BatchLimits::builder()
            .max_items(NonZeroUsize::new(3).expect("positive"))
            .max_bytes(NonZeroUsize::new(8).expect("positive"))
            .build()
            .expect("bounded");
        assert_eq!(limits.check(3, 8), Ok(()));
        assert_eq!(
            limits.check(4, 8),
            Err(BatchLimitExceeded::Items {
                actual: 4,
                maximum: 3
            })
        );
        assert_eq!(
            limits.check(3, 9),
            Err(BatchLimitExceeded::Bytes {
                actual: 9,
                maximum: 8
            })
        );
    }

    #[test]
    fn allows_one_limit_without_inventing_the_other() {
        let limits = BatchLimits::builder()
            .max_items(NonZeroUsize::MIN)
            .build()
            .expect("bounded");
        assert_eq!(limits.check(1, usize::MAX), Ok(()));
        assert_eq!(
            limits.check(2, 0),
            Err(BatchLimitExceeded::Items {
                actual: 2,
                maximum: 1
            })
        );
    }
}
