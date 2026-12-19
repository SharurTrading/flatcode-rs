use crate::weighted_occupancy::{CapacityError, weighted_occupancy};
use std::ops::Range;

#[test]
fn weighted_sweep_matches_counting_units_at_each_tick() {
    let bookings: Vec<_> = (0..=6)
        .flat_map(|start| (start..=6).map(move |end| start..end))
        .flat_map(|span| [0, 1, 3].map(|units| (span.clone(), units)))
        .collect();
    for first in &bookings {
        for second in &bookings {
            let pair = [first.clone(), second.clone()];
            for demand in [0, 1, 2, 4] {
                check_capacity(&pair, demand);
            }
        }
    }
}

fn check_capacity(bookings: &[(Range<u64>, u64)], demand: u64) {
    let units = |tick: u64| -> u64 {
        bookings
            .iter()
            .filter(|(span, _)| span.contains(&tick))
            .map(|(_, quantity)| quantity)
            .sum()
    };
    let capacity = 3;
    let window = 1..5;
    let result = weighted_occupancy(bookings.iter().cloned(), window.clone(), capacity, demand);
    if let Some(tick) = (0..6).find(|&tick| units(tick) > capacity) {
        assert_eq!(result, Err(CapacityError::Exceeded(tick)), "{bookings:?}");
        return;
    }

    let usage = result.unwrap();
    let peak = window.clone().map(units).max().unwrap();
    let earliest = window.clone().find(|&tick| units(tick) == peak).unwrap();
    assert_eq!(
        (usage.peak, usage.first_peak),
        (peak, earliest),
        "{bookings:?}"
    );
    let expected: Vec<_> = window
        .filter(|&tick| units(tick).saturating_add(demand) > capacity)
        .collect();
    let blocked: Vec<_> = usage.blocked.iter().cloned().flatten().collect();
    assert_eq!(blocked, expected, "{bookings:?}, demand {demand}");
    assert!(
        usage
            .blocked
            .windows(2)
            .all(|pair| pair[0].end < pair[1].start)
    );
}
