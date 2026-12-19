//! Compute a FIFO eviction prefix under a total weight budget.
use std::num::NonZeroU64;

/// Returns the shortest oldest-first eviction prefix length that makes the
/// proposed insert fit. Returns `None` when the incoming value is oversized
/// or the existing weights exceed capacity.
#[must_use]
pub fn weighted_eviction(
    weights: &[NonZeroU64],
    incoming: NonZeroU64,
    capacity: NonZeroU64,
) -> Option<usize> {
    let mut available = capacity.get();
    for weight in weights {
        available = available.checked_sub(weight.get())?;
    }
    if incoming > capacity {
        return None;
    }
    if incoming.get() <= available {
        return Some(0);
    }
    for (index, weight) in weights.iter().enumerate() {
        available = available.checked_add(weight.get())?;
        if incoming.get() <= available {
            return index.checked_add(1);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evicts_only_the_required_oldest_prefix() {
        let weights = [
            NonZeroU64::new(2).expect("positive"),
            NonZeroU64::new(3).expect("positive"),
            NonZeroU64::MIN,
        ];
        assert_eq!(
            weighted_eviction(
                &weights,
                NonZeroU64::new(4).expect("positive"),
                NonZeroU64::new(7).expect("positive")
            ),
            Some(2)
        );
    }
    #[test]
    fn exact_fit_needs_no_eviction() {
        assert_eq!(
            weighted_eviction(&[], NonZeroU64::MAX, NonZeroU64::MAX),
            Some(0)
        );
        assert_eq!(
            weighted_eviction(
                &[NonZeroU64::MIN],
                NonZeroU64::MIN,
                NonZeroU64::new(2).expect("positive")
            ),
            Some(0)
        );
    }
    #[test]
    fn rejects_oversize_and_inconsistent_existing_weights() {
        assert_eq!(
            weighted_eviction(&[], NonZeroU64::MAX, NonZeroU64::MIN),
            None
        );
        assert_eq!(
            weighted_eviction(
                &[NonZeroU64::MAX, NonZeroU64::MIN],
                NonZeroU64::MIN,
                NonZeroU64::MAX
            ),
            None
        );
    }
}
