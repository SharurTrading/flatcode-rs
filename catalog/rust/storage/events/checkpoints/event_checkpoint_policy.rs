//! Determine whether a projection needs a new checkpoint.
use std::num::NonZeroU64;

/// Returns true when unapplied checkpoint progress reaches the event limit or
/// dirty state has aged to the tick limit. No progress needs no checkpoint.
/// Returns `None` for regressing positions or clock.
#[must_use]
pub fn event_checkpoint_policy(
    checkpoint: u64,
    head: u64,
    saved_at: u64,
    now: u64,
    events: NonZeroU64,
    ticks: NonZeroU64,
) -> Option<bool> {
    let pending = head.checked_sub(checkpoint)?;
    let age = now.checked_sub(saved_at)?;
    Some(pending > 0 && (pending >= events.get() || age >= ticks.get()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn either_event_count_or_age_can_trigger_checkpoint() {
        let limit = NonZeroU64::new(3).expect("positive");
        assert_eq!(
            event_checkpoint_policy(5, 8, 10, 10, limit, limit),
            Some(true)
        );
        assert_eq!(
            event_checkpoint_policy(5, 6, 10, 13, limit, limit),
            Some(true)
        );
        assert_eq!(
            event_checkpoint_policy(5, 6, 10, 12, limit, limit),
            Some(false)
        );
    }
    #[test]
    fn clean_checkpoint_needs_no_write_even_at_max_age() {
        assert_eq!(
            event_checkpoint_policy(0, 0, 0, u64::MAX, NonZeroU64::MIN, NonZeroU64::MIN),
            Some(false)
        );
    }
    #[test]
    fn regressing_head_or_clock_is_invalid() {
        assert_eq!(
            event_checkpoint_policy(5, 4, 10, 11, NonZeroU64::MIN, NonZeroU64::MIN),
            None
        );
        assert_eq!(
            event_checkpoint_policy(5, 6, 10, 9, NonZeroU64::MIN, NonZeroU64::MIN),
            None
        );
    }
}
