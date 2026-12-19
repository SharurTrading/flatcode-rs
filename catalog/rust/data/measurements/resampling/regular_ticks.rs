//! Bounded regular timestamp grids.

use std::num::NonZeroU64;
/// Invalid grid bounds or capacity.
#[derive(Debug, PartialEq, Eq)]
pub enum GridError {
    /// End precedes the start.
    Reversed,
    /// Requested grid exceeds available sample budget.
    Limit,
}
/// Builds timestamps separated by the step through the inclusive end.
///
/// # Errors
/// Reports reversed endpoints or too many samples.
pub fn regular_ticks(
    start: u64,
    end: u64,
    step: NonZeroU64,
    limit: usize,
) -> Result<Vec<u64>, GridError> {
    let span = end.checked_sub(start).ok_or(GridError::Reversed)?;
    let count = u128::from(span.checked_div(step.get()).ok_or(GridError::Limit)?)
        .checked_add(1)
        .ok_or(GridError::Limit)?;
    let count = usize::try_from(count).map_err(|_| GridError::Limit)?;
    if count > limit {
        return Err(GridError::Limit);
    }
    let mut ticks = Vec::new();
    let mut tick = start;
    for index in 0..count {
        ticks.push(tick);
        if index.saturating_add(1) < count {
            tick = tick.checked_add(step.get()).ok_or(GridError::Limit)?;
        }
    }
    Ok(ticks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_includes_start_and_last_aligned_tick() {
        assert_eq!(
            regular_ticks(3, 10, NonZeroU64::new(3).expect("positive step"), 3),
            Ok(vec![3, 6, 9])
        );
    }

    #[test]
    fn accepts_maximum_clock_at_single_point() {
        assert_eq!(
            regular_ticks(u64::MAX, u64::MAX, NonZeroU64::MIN, 1),
            Ok(vec![u64::MAX])
        );
    }

    #[test]
    fn rejects_excess_count_and_reversed_span() {
        assert_eq!(
            regular_ticks(0, u64::MAX, NonZeroU64::MIN, 100),
            Err(GridError::Limit)
        );
        assert_eq!(
            regular_ticks(2, 1, NonZeroU64::MIN, 10),
            Err(GridError::Reversed)
        );
    }
}
