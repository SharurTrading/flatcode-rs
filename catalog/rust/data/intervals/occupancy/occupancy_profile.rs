//! Concurrent interval counts.

use crate::{clip_intervals::clip_intervals, merge_ranges::InvalidRange};
use std::{collections::BTreeMap, ops::Range};
/// A nonempty period and the number of active intervals.
#[derive(Debug, PartialEq, Eq)]
pub struct Occupancy {
    /// Half-open segment.
    pub span: Range<u64>,
    /// Concurrent intervals throughout this segment.
    pub active: usize,
}
/// Sweep clipped ranges into maximal constant occupancy segments including idle periods.
/// Half-open bounds. Duplicate intervals count separately. No per-tick expansion.
///
/// # Errors
/// Rejects reversed intervals or bounds.
pub fn occupancy_profile(
    ranges: &[Range<u64>],
    bounds: Range<u64>,
) -> Result<Vec<Occupancy>, InvalidRange> {
    let mut events = BTreeMap::<u64, (usize, usize)>::new();
    for interval in clip_intervals(ranges, bounds.clone())? {
        let (starts, _) = events.entry(interval.start).or_default();
        *starts = starts.saturating_add(1);
        let (_, ends) = events.entry(interval.end).or_default();
        *ends = ends.saturating_add(1);
    }
    let mut active = 0usize;
    let mut start = bounds.start;
    let mut result = Vec::new();
    for (time, (starts, ends)) in events {
        if starts == ends {
            continue;
        }
        if start < time {
            result.push(Occupancy {
                span: start..time,
                active,
            });
        }
        active = active.saturating_sub(ends).saturating_add(starts);
        start = time;
    }
    if start < bounds.end {
        result.push(Occupancy {
            span: start..bounds.end,
            active,
        });
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn equal_arrivals_and_departures_preserve_one_continuous_level() {
        let spans = [1..4, 4..8, 3..6, 3..6];
        let profile = occupancy_profile(&spans, 2..10).unwrap();
        assert_eq!(
            profile
                .iter()
                .map(|s| (s.span.clone(), s.active))
                .collect::<Vec<_>>(),
            [(2..3, 1), (3..6, 3), (6..8, 1), (8..10, 0)]
        );
        for tick in 2..10 {
            let expected = spans.iter().filter(|r| r.contains(&tick)).count();
            assert_eq!(
                profile
                    .iter()
                    .find(|s| s.span.contains(&tick))
                    .unwrap()
                    .active,
                expected
            );
        }
    }

    #[test]
    fn rejects_invalid_intervals_outside_the_window() {
        let end = 8;
        assert_eq!(occupancy_profile(&[1..2, 10..end], 0..3), Err(InvalidRange));
    }
}
