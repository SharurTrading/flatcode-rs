//! Split ordered events into idle-separated sessions.

use std::ops::Range;
/// Returns half-open session ranges.
///
/// # Errors
/// Reports the position of the first decreasing timestamp.
pub fn session_ranges(ticks: &[u64], idle: u64) -> Result<Vec<Range<usize>>, usize> {
    let mut sessions = Vec::new();
    let mut start = 0;
    let Some(&first) = ticks.first() else {
        return Ok(sessions);
    };
    let mut previous = first;
    for (position, &tick) in ticks.iter().enumerate().skip(1) {
        let gap = tick.checked_sub(previous).ok_or(position)?;
        if gap > idle {
            sessions.push(start..position);
            start = position;
        }
        previous = tick;
    }
    sessions.push(start..ticks.len());
    Ok(sessions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gap_at_limit_stays_in_session() {
        assert_eq!(session_ranges(&[0, 4, 4, 9], 4), Ok(vec![0..3, 3..4]));
    }

    #[test]
    fn rejects_reversed_event_time() {
        assert_eq!(session_ranges(&[1, 3, 2], 4), Err(2));
    }

    #[test]
    fn empty_and_singleton() {
        assert_eq!(session_ranges(&[], 0), Ok(vec![]));
        assert_eq!(
            session_ranges(&[u64::MAX], 0),
            Ok(std::iter::once(0..1).collect())
        );
    }
}
