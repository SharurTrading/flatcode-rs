//! Peak concurrent reserved capacity over a set of bookings.
use std::num::NonZeroU64;

/// Returns peak total reserved units. Intervals are `(start, end, units)`,
/// with inclusive start and exclusive end. Returns `None` for invalid intervals
/// or an arithmetic overflow.
#[must_use]
pub fn reservation_peak(reservations: &[(u64, u64, NonZeroU64)]) -> Option<u128> {
    let mut events = Vec::new();
    for &(start, end, units) in reservations {
        if start >= end {
            return None;
        }
        events.push((start, true, units));
        events.push((end, false, units));
    }
    events.sort_unstable();
    let mut active = 0u128;
    let mut peak = 0;
    for (_, starts, units) in events {
        active = if starts {
            active.checked_add(u128::from(units.get()))?
        } else {
            active.checked_sub(u128::from(units.get()))?
        };
        peak = peak.max(active);
    }
    Some(peak)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sums_only_simultaneously_active_units() {
        let units = NonZeroU64::new(3).expect("positive units");
        assert_eq!(
            reservation_peak(&[(0, 3, units), (1, 2, units), (3, 4, units)]),
            Some(6)
        );
    }
    #[test]
    fn adjacent_intervals_share_capacity_without_overlap() {
        assert_eq!(
            reservation_peak(&[(0, 1, NonZeroU64::MAX), (1, u64::MAX, NonZeroU64::MAX)]),
            Some(u128::from(u64::MAX))
        );
        assert_eq!(reservation_peak(&[]), Some(0));
    }
    #[test]
    fn rejects_empty_or_reversed_intervals() {
        assert_eq!(reservation_peak(&[(1, 1, NonZeroU64::MIN)]), None);
        assert_eq!(reservation_peak(&[(2, 1, NonZeroU64::MIN)]), None);
    }
    #[test]
    fn matches_tick_by_tick_reference_for_small_overlapping_intervals() {
        for first_start in 0..4u64 {
            for first_end in first_start.saturating_add(1)..=4u64 {
                for second_start in 0..4u64 {
                    for second_end in second_start.saturating_add(1)..=4u64 {
                        let reservations = [
                            (first_start, first_end, NonZeroU64::MIN),
                            (
                                second_start,
                                second_end,
                                NonZeroU64::new(2).expect("positive"),
                            ),
                        ];
                        let expected = (0..4)
                            .map(|tick| {
                                reservations
                                    .iter()
                                    .filter(|(start, end, _)| (*start..*end).contains(&tick))
                                    .map(|(_, _, units)| u128::from(units.get()))
                                    .sum::<u128>()
                            })
                            .max();
                        assert_eq!(reservation_peak(&reservations), expected);
                    }
                }
            }
        }
    }
}
