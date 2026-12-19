//! Optimistic append for an in-memory event stream.
use std::ops::Range;

/// Appends all events only when the expected stream length matches.
/// Returns the appended zero-based index range.
/// # Errors
/// Returns the incoming events intact on revision mismatch or length overflow.
pub fn event_append_version<T>(
    events: &mut Vec<T>,
    expected: usize,
    incoming: Vec<T>,
) -> Result<Range<usize>, Vec<T>> {
    if events.len() != expected {
        return Err(incoming);
    }
    let Some(end) = expected.checked_add(incoming.len()) else {
        return Err(incoming);
    };
    events.extend(incoming);
    Ok(expected..end)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn appends_batch_at_expected_revision() {
        let mut events = vec!["created"];
        assert_eq!(
            event_append_version(&mut events, 1, vec!["edited", "saved"]),
            Ok(1..3)
        );
        assert_eq!(events, vec!["created", "edited", "saved"]);
    }
    #[test]
    fn empty_batch_has_empty_index_range() {
        let mut events = vec![1];
        assert_eq!(event_append_version(&mut events, 1, vec![]), Ok(1..1));
        assert_eq!(events, vec![1]);
    }
    #[test]
    fn stale_writer_recovers_batch_without_mutating_stream() {
        let mut events = vec!["created"];
        let rejected = event_append_version(&mut events, 0, vec!["edited"]).expect_err("stale");
        assert_eq!(events, vec!["created"]);
        assert_eq!(event_append_version(&mut events, 1, rejected), Ok(1..2));
    }
}
