//! Compute the next phase-aligned periodic deadline without catch-up ticks.

use std::num::NonZeroU64;

/// Returns the first periodic timestamp strictly greater than `now`.
///
/// Ticks begin at `origin` and repeat after every positive period. If the
/// clock is before the origin, the origin is next. Overflow yields `None`.
#[must_use]
pub fn next_periodic_tick(origin: u64, now: u64, period: NonZeroU64) -> Option<u64> {
    let Some(elapsed) = now.checked_sub(origin) else {
        return Some(origin);
    };
    let remainder = elapsed.checked_rem(period.get())?;
    now.checked_add(period.get().saturating_sub(remainder))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_next_tick_strictly_after_now() {
        let period = NonZeroU64::new(10).expect("nonzero test input");
        for (now, expected) in [(99, 100), (100, 110), (101, 110), (199, 200), (200, 210)] {
            assert_eq!(next_periodic_tick(100, now, period), Some(expected));
        }
    }

    #[test]
    fn returns_none_when_next_tick_overflows() {
        let period = NonZeroU64::new(10).expect("positive period");
        assert_eq!(next_periodic_tick(u64::MAX, 0, period), Some(u64::MAX));
        assert_eq!(next_periodic_tick(0, u64::MAX, period), None);
        assert_eq!(
            next_periodic_tick(
                u64::MAX.saturating_sub(1),
                u64::MAX.saturating_sub(1),
                NonZeroU64::MIN
            ),
            Some(u64::MAX)
        );
    }
}
