//! Classify a cached response against freshness and stale-serving windows.
/// Whether a stored value may be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Freshness {
    /// The value is still fresh.
    Fresh,
    /// The value should be refreshed but may still be served.
    Stale,
    /// The value must not be served.
    Expired,
}

/// Classifies the age using half-open duration windows; a zero duration skips
/// that window. Returns `None` if time moved backwards.
#[must_use]
pub fn freshness_window(
    stored_at: u64,
    now: u64,
    fresh_ticks: u64,
    stale_ticks: u64,
) -> Option<Freshness> {
    let age = now.checked_sub(stored_at)?;
    Some(if age < fresh_ticks {
        Freshness::Fresh
    } else if age.saturating_sub(fresh_ticks) < stale_ticks {
        Freshness::Stale
    } else {
        Freshness::Expired
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classifies_both_window_boundaries() {
        assert_eq!(freshness_window(10, 12, 3, 2), Some(Freshness::Fresh));
        assert_eq!(freshness_window(10, 13, 3, 2), Some(Freshness::Stale));
        assert_eq!(freshness_window(10, 15, 3, 2), Some(Freshness::Expired));
    }
    #[test]
    fn tolerates_total_lifetime_above_maximum_tick() {
        assert_eq!(
            freshness_window(0, u64::MAX, u64::MAX, 1),
            Some(Freshness::Stale)
        );
        assert_eq!(freshness_window(0, 0, 0, 0), Some(Freshness::Expired));
    }
    #[test]
    fn rejects_backward_clock() {
        assert_eq!(freshness_window(5, 4, 1, 1), None);
    }
}
