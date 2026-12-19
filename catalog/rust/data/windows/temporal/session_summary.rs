//! Observed summaries of idle-separated event sessions.

use crate::session_ranges::session_ranges;
/// A session's observed extent and count.
#[derive(Debug, PartialEq, Eq)]
pub struct SessionSummary {
    /// First event timestamp.
    pub first: u64,
    /// Last event timestamp.
    pub last: u64,
    /// Count of observed events.
    pub count: usize,
}
/// Summarizes each nonempty session.
///
/// # Errors
/// Reports the first decreasing timestamp position.
pub fn session_summary(ticks: &[u64], idle: u64) -> Result<Vec<SessionSummary>, usize> {
    session_ranges(ticks, idle)?
        .into_iter()
        .map(|range| {
            let position = range.start;
            let session = ticks.get(range).ok_or(position)?;
            Ok(SessionSummary {
                first: *session.first().ok_or(position)?,
                last: *session.last().ok_or(position)?,
                count: session.len(),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summarizes_each_gap_separated_session() {
        assert_eq!(
            session_summary(&[1, 2, 2, 10], 3),
            Ok(vec![
                SessionSummary {
                    first: 1,
                    last: 2,
                    count: 3
                },
                SessionSummary {
                    first: 10,
                    last: 10,
                    count: 1
                }
            ])
        );
    }

    #[test]
    fn preserves_maximum_tick() {
        assert_eq!(
            session_summary(&[u64::MAX], 0),
            Ok(vec![SessionSummary {
                first: u64::MAX,
                last: u64::MAX,
                count: 1
            }])
        );
    }

    #[test]
    fn invalid_order_propagates() {
        assert_eq!(session_summary(&[3, 2], 1), Err(1));
    }
}
