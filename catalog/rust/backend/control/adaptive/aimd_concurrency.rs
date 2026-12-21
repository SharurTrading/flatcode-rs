//! Adjust an integer concurrency limit using additive increase and multiplicative decrease.

use std::num::NonZeroUsize;

/// Invalid concurrency bounds or initial limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidBounds;

/// Bounded additive-increase, multiplicative-decrease limit.
pub struct AimdConcurrency {
    minimum: usize,
    maximum: usize,
    limit: usize,
}

impl AimdConcurrency {
    /// Create a target within positive inclusive bounds.
    ///
    /// # Errors
    /// Rejects an inverted range or initial value outside it.
    pub fn new(
        minimum: NonZeroUsize,
        maximum: usize,
        initial: usize,
    ) -> Result<Self, InvalidBounds> {
        if initial < minimum.get() || initial > maximum {
            return Err(InvalidBounds);
        }
        Ok(Self {
            minimum: minimum.get(),
            maximum,
            limit: initial,
        })
    }

    /// Raise the target by one without exceeding its configured maximum.
    pub fn success(&mut self) {
        self.limit = self.limit.saturating_add(1).min(self.maximum);
    }

    /// Halve the target, keeping it at or above the configured minimum.
    pub fn congestion(&mut self) {
        self.limit = (self.limit / 2).max(self.minimum);
    }

    /// Return the current concurrency target.
    #[must_use]
    pub const fn limit(&self) -> usize {
        self.limit
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn increases_additively_and_reduces_multiplicatively() {
        let mut controller = AimdConcurrency::new(NonZeroUsize::MIN, 8, 4).expect("valid");
        controller.success();
        assert_eq!(controller.limit(), 5);
        controller.congestion();
        assert_eq!(controller.limit(), 2);
    }

    #[test]
    fn honors_minimum_and_maximum_limits() {
        let minimum = NonZeroUsize::new(2).expect("positive");
        let mut controller = AimdConcurrency::new(minimum, 3, 3).expect("valid");
        controller.success();
        assert_eq!(controller.limit(), 3);
        controller.congestion();
        controller.congestion();
        assert_eq!(controller.limit(), 2);
    }
}
