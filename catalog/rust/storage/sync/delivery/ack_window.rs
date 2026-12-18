//! Bounded out-of-order acknowledgement with a contiguous watermark.

use std::collections::BTreeSet;
use std::num::NonZeroU64;

/// Outcome of receiving a sequence acknowledgement.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AckOutcome {
    /// Newly accepted, potentially advancing the watermark.
    Accepted,
    /// Already known.
    Duplicate,
    /// Outside the bounded lookahead window.
    OutsideWindow,
}

/// Tracks contiguous receipts and a bounded lookahead of out-of-order receipts.
///
/// The caller acknowledges only durably accepted messages when crash recovery matters.
#[derive(Debug)]
pub struct AckWindow {
    through: u64,
    lookahead: NonZeroU64,
    pending: BTreeSet<u64>,
}

impl AckWindow {
    /// Starts from a caller-validated contiguous checkpoint.
    #[must_use]
    pub const fn new(through: u64, lookahead: NonZeroU64) -> Self {
        Self {
            through,
            lookahead,
            pending: BTreeSet::new(),
        }
    }

    /// Returns the highest contiguous acknowledged sequence.
    #[must_use]
    pub const fn through(&self) -> u64 {
        self.through
    }

    /// Acknowledges an in-window sequence and closes all newly contiguous gaps.
    pub fn acknowledge(&mut self, sequence: u64) -> AckOutcome {
        if sequence <= self.through || self.pending.contains(&sequence) {
            return AckOutcome::Duplicate;
        }
        if sequence.saturating_sub(self.through) > self.lookahead.get() {
            return AckOutcome::OutsideWindow;
        }
        self.pending.insert(sequence);
        while let Some(next) = self.through.checked_add(1) {
            if !self.pending.remove(&next) {
                break;
            }
            self.through = next;
        }
        AckOutcome::Accepted
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acknowledgements_advance_only_over_contiguous_sequences() {
        let mut window = AckWindow::new(0, NonZeroU64::new(3).expect("positive window size"));
        assert_eq!(window.acknowledge(4), AckOutcome::OutsideWindow);
        assert_eq!(window.acknowledge(3), AckOutcome::Accepted);
        assert_eq!(window.acknowledge(3), AckOutcome::Duplicate);
        assert_eq!(window.through(), 0);
        assert_eq!(window.acknowledge(1), AckOutcome::Accepted);
        assert_eq!(window.through(), 1);
        assert_eq!(window.acknowledge(2), AckOutcome::Accepted);
        assert_eq!(window.through(), 3);
        assert_eq!(window.acknowledge(1), AckOutcome::Duplicate);
    }

    #[test]
    fn window_can_acknowledge_final_sequence_number() {
        let mut final_window = AckWindow::new(u64::MAX.saturating_sub(1), NonZeroU64::MIN);
        assert_eq!(final_window.acknowledge(u64::MAX), AckOutcome::Accepted);
        assert_eq!(final_window.through(), u64::MAX);
    }
}
