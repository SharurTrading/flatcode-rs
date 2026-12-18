//! Decide a delivery quorum from deduplicated recipient receipts.

use crate::delivery_tracker::DeliveryCounts;
use std::num::NonZeroUsize;

/// Whether a delivery threshold is reached or still attainable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuorumStatus {
    /// Enough recipients have delivered.
    Reached,
    /// Outstanding recipients can still satisfy the threshold.
    Pending,
    /// Even if all outstanding recipients succeed, the threshold cannot be met.
    Impossible,
}

/// The required number of successful deliveries exceeds the recipient count,
/// or supplied counts are unrepresentable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidQuorum;

/// Determines an inclusive minimum-success threshold.
///
/// Use counts from one fixed recipient set, such as `DeliveryTracker`.
/// The threshold must be positive and at most the total recipient count.
///
/// # Errors
/// Rejects an impossible configured threshold or overflowing sample counts.
pub fn delivery_quorum(
    counts: DeliveryCounts,
    required: NonZeroUsize,
) -> Result<QuorumStatus, InvalidQuorum> {
    let possible = counts
        .delivered
        .checked_add(counts.pending)
        .ok_or(InvalidQuorum)?;
    let total = possible.checked_add(counts.rejected).ok_or(InvalidQuorum)?;
    if required.get() > total {
        return Err(InvalidQuorum);
    }
    Ok(if counts.delivered >= required.get() {
        QuorumStatus::Reached
    } else if possible < required.get() {
        QuorumStatus::Impossible
    } else {
        QuorumStatus::Pending
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::delivery_tracker::{DeliveryTracker, Receipt};

    #[test]
    fn reports_pending_reached_impossible_and_invalid_quorum() {
        let mut delivery = DeliveryTracker::new(["a", "b", "c"]);
        let required = NonZeroUsize::new(2).expect("nonzero test input");
        assert_eq!(
            delivery_quorum(delivery.counts(), required),
            Ok(QuorumStatus::Pending)
        );
        delivery.record(&"b", Receipt::Delivered);
        delivery.record(&"b", Receipt::Delivered);
        assert_eq!(
            delivery_quorum(delivery.counts(), required),
            Ok(QuorumStatus::Pending)
        );
        delivery.record(&"a", Receipt::Rejected);
        assert_eq!(
            delivery_quorum(delivery.counts(), required),
            Ok(QuorumStatus::Pending)
        );
        delivery.record(&"c", Receipt::Rejected);
        assert_eq!(
            delivery_quorum(delivery.counts(), required),
            Ok(QuorumStatus::Impossible)
        );
        assert_eq!(
            delivery_quorum(delivery.counts(), NonZeroUsize::MIN),
            Ok(QuorumStatus::Reached)
        );
        assert_eq!(
            delivery_quorum(
                delivery.counts(),
                NonZeroUsize::new(4).expect("nonzero test input")
            ),
            Err(InvalidQuorum)
        );
        assert_eq!(
            delivery_quorum(
                DeliveryCounts {
                    pending: usize::MAX,
                    delivered: 1,
                    rejected: 0
                },
                required
            ),
            Err(InvalidQuorum)
        );
    }
}
