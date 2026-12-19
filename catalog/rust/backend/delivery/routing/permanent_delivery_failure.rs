//! Decide whether a failed delivery can be retried within its constraints.

/// Outcome after a delivery attempt fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeliveryDecision {
    /// Failure category does not permit retry.
    Permanent,
    /// Attempt allowance is spent.
    Exhausted,
    /// Earliest next dispatch misses the inclusive deadline.
    Expired,
    /// Retry may be dispatched at this tick.
    RetryAt(u64),
}

/// Chooses a retry only when classification, remaining attempts and deadline
/// permit it. An unrepresentable next tick is expired.
#[must_use]
pub fn permanent_delivery_failure(
    retryable: bool,
    attempts_remaining: u64,
    now: u64,
    delay: u64,
    deadline: u64,
) -> DeliveryDecision {
    if !retryable {
        return DeliveryDecision::Permanent;
    }
    if attempts_remaining == 0 {
        return DeliveryDecision::Exhausted;
    }
    match now.checked_add(delay) {
        Some(next) if next <= deadline => DeliveryDecision::RetryAt(next),
        _ => DeliveryDecision::Expired,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn retry_allowed_at_exact_deadline() {
        assert_eq!(
            permanent_delivery_failure(true, 1, 5, 3, 8),
            DeliveryDecision::RetryAt(8)
        );
        assert_eq!(
            permanent_delivery_failure(true, 1, u64::MAX, 0, u64::MAX),
            DeliveryDecision::RetryAt(u64::MAX)
        );
    }
    #[test]
    fn permanent_and_exhausted_failures_end_delivery() {
        assert_eq!(
            permanent_delivery_failure(false, 1, 5, 0, 8),
            DeliveryDecision::Permanent
        );
        assert_eq!(
            permanent_delivery_failure(true, 0, 5, 0, 8),
            DeliveryDecision::Exhausted
        );
    }
    #[test]
    fn overflow_or_late_retry_is_expired() {
        assert_eq!(
            permanent_delivery_failure(true, 1, 5, 4, 8),
            DeliveryDecision::Expired
        );
        assert_eq!(
            permanent_delivery_failure(true, 1, u64::MAX, 1, u64::MAX),
            DeliveryDecision::Expired
        );
    }
}
