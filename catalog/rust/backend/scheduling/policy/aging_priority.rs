//! Select an eligible work item with priority aging and stable ties.

use std::num::NonZeroU64;

/// Input metadata for priority aging.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AgingItem {
    /// Lower values are higher priority.
    pub priority: u64,
    /// Absolute time at which this item becomes eligible.
    pub queued_at: u64,
}

/// Returns the position of the highest aged priority among eligible inputs.
///
/// Each full wait period decreases numeric priority by one, saturating at
/// zero. Stable input order resolves ties. A future timestamp is ineligible.
#[must_use]
pub fn aging_priority(items: &[AgingItem], now: u64, period: NonZeroU64) -> Option<usize> {
    items
        .iter()
        .enumerate()
        .filter_map(|(index, item)| {
            let waited = now.checked_sub(item.queued_at)?;
            let periods = waited.checked_div(period.get())?;
            Some((index, item.priority.saturating_sub(periods)))
        })
        .min_by_key(|(_, priority)| *priority)
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_ready_item_by_aged_priority_and_skips_future_items() {
        let period = NonZeroU64::new(10).expect("nonzero test input");
        let items = [
            AgingItem {
                priority: 3,
                queued_at: 0,
            },
            AgingItem {
                priority: 1,
                queued_at: 20,
            },
            AgingItem {
                priority: 0,
                queued_at: 100,
            },
        ];
        assert_eq!(aging_priority(&items, 20, period), Some(0));
        assert_eq!(aging_priority(&items, 101, period), Some(0));
        assert_eq!(aging_priority(&items[1..], 19, period), None);
        assert_eq!(aging_priority(&items, 0, period), Some(0));
        assert_eq!(aging_priority(&[], u64::MAX, period), None);
    }
}
