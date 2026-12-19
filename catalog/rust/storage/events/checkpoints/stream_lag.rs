//! Classify stream cursor lag against retained history.
/// Consumer recovery status and distance from source head in events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StreamLag {
    /// Offset matches exclusive source head.
    Current,
    /// All missing events remain available.
    Replayable(u64),
    /// Some missing events were pruned.
    Pruned(u64),
    /// Consumer is ahead of the authoritative head.
    Ahead(u64),
}

/// Classifies an offset; reversed retained bounds return `None`.
#[must_use]
pub fn stream_lag(offset: u64, first: u64, head: u64) -> Option<StreamLag> {
    if first > head {
        return None;
    }
    Some(match offset.cmp(&head) {
        std::cmp::Ordering::Equal => StreamLag::Current,
        std::cmp::Ordering::Greater => StreamLag::Ahead(offset.saturating_sub(head)),
        std::cmp::Ordering::Less if offset < first => {
            StreamLag::Pruned(head.saturating_sub(offset))
        }
        std::cmp::Ordering::Less => StreamLag::Replayable(head.saturating_sub(offset)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identifies_replayable_and_pruned_lag_at_retention_boundary() {
        assert_eq!(stream_lag(5, 5, 10), Some(StreamLag::Replayable(5)));
        assert_eq!(stream_lag(4, 5, 10), Some(StreamLag::Pruned(6)));
    }
    #[test]
    fn current_offset_at_maximum_is_reported_current() {
        assert_eq!(stream_lag(u64::MAX, 0, u64::MAX), Some(StreamLag::Current));
    }
    #[test]
    fn reports_future_and_rejects_inconsistent_retention_bounds() {
        assert_eq!(stream_lag(11, 5, 10), Some(StreamLag::Ahead(1)));
        assert_eq!(stream_lag(10, 11, 10), None);
    }
}
