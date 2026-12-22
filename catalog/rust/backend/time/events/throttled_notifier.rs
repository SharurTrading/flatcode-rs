//! Leading-edge throttling with one trailing notification per window.

use std::fmt;

/// Invalid throttled notifier configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThrottleConfigError {
    /// The throttle interval must be positive.
    ZeroInterval,
}

impl fmt::Display for ThrottleConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("throttle interval must be positive")
    }
}

impl std::error::Error for ThrottleConfigError {}

/// Fires at most once per interval, immediately, then once more trailing.
///
/// [`ThrottledNotifier::notify`] is the leading edge: it fires when nothing
/// has fired yet or the interval since the last firing has elapsed, and
/// otherwise records one pending notification no matter how often it is
/// called. [`ThrottledNotifier::poll`] is the trailing edge: it fires the
/// pending notification once the window has elapsed. Either firing clears
/// the pending flag and restarts the window. Ticks come from one clock; a
/// tick earlier than the last firing counts as no time elapsed.
#[derive(Debug)]
pub struct ThrottledNotifier {
    interval_ticks: u64,
    last_fired_tick: Option<u64>,
    pending: bool,
}

impl ThrottledNotifier {
    /// Creates a notifier that fires at most once per `interval_ticks`.
    ///
    /// # Errors
    /// Returns an error if the interval is zero.
    pub fn new(interval_ticks: u64) -> Result<Self, ThrottleConfigError> {
        if interval_ticks == 0 {
            return Err(ThrottleConfigError::ZeroInterval);
        }
        Ok(Self {
            interval_ticks,
            last_fired_tick: None,
            pending: false,
        })
    }

    /// Offers an event, returning `true` when it should fire now.
    ///
    /// A suppressed event becomes the single pending trailing notification.
    pub fn notify(&mut self, now_tick: u64) -> bool {
        if self.window_elapsed(now_tick) {
            self.fire(now_tick);
            true
        } else {
            self.pending = true;
            false
        }
    }

    /// Returns `true` once when a pending notification's window has elapsed.
    pub fn poll(&mut self, now_tick: u64) -> bool {
        if self.pending && self.window_elapsed(now_tick) {
            self.fire(now_tick);
            true
        } else {
            false
        }
    }

    /// Reports whether a trailing notification is waiting for its window.
    #[must_use]
    pub fn pending(&self) -> bool {
        self.pending
    }

    /// Returns the tick of the most recent firing, if any.
    #[must_use]
    pub fn last_fired_tick(&self) -> Option<u64> {
        self.last_fired_tick
    }

    fn window_elapsed(&self, now_tick: u64) -> bool {
        self.last_fired_tick
            .is_none_or(|fired_tick| now_tick.saturating_sub(fired_tick) >= self.interval_ticks)
    }

    fn fire(&mut self, now_tick: u64) {
        self.last_fired_tick = Some(now_tick);
        self.pending = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notifier(interval_ticks: u64) -> ThrottledNotifier {
        ThrottledNotifier::new(interval_ticks).expect("positive interval")
    }

    #[test]
    fn zero_interval_is_rejected() {
        assert!(matches!(
            ThrottledNotifier::new(0),
            Err(ThrottleConfigError::ZeroInterval)
        ));
    }

    #[test]
    fn first_notify_fires_on_leading_edge() {
        let mut throttle = notifier(10);
        assert_eq!(throttle.last_fired_tick(), None);
        assert!(throttle.notify(100));
        assert_eq!(throttle.last_fired_tick(), Some(100));
        assert!(!throttle.pending());
    }

    #[test]
    fn notify_inside_window_is_suppressed_and_pending() {
        let mut throttle = notifier(10);
        assert!(throttle.notify(0));
        assert!(!throttle.notify(9));
        assert!(throttle.pending());
        assert_eq!(throttle.last_fired_tick(), Some(0));
    }

    #[test]
    fn poll_fires_trailing_notification_at_window_boundary() {
        let mut throttle = notifier(10);
        assert!(throttle.notify(0));
        assert!(!throttle.notify(4));
        assert!(!throttle.poll(9));
        assert!(throttle.pending());
        assert!(throttle.poll(10));
        assert!(!throttle.pending());
        assert_eq!(throttle.last_fired_tick(), Some(10));
        assert!(!throttle.poll(25));
    }

    #[test]
    fn repeated_notifies_coalesce_into_one_trailing_firing() {
        let mut throttle = notifier(10);
        assert!(throttle.notify(0));
        assert!(!throttle.notify(1));
        assert!(!throttle.notify(2));
        assert!(!throttle.notify(3));
        assert!(throttle.poll(10));
        assert!(!throttle.poll(20));
        assert!(!throttle.pending());
    }

    #[test]
    fn notify_after_window_fires_leading_and_clears_pending() {
        let mut throttle = notifier(10);
        assert!(throttle.notify(0));
        assert!(!throttle.notify(5));
        assert!(throttle.notify(10));
        assert!(!throttle.pending());
        assert_eq!(throttle.last_fired_tick(), Some(10));
        assert!(!throttle.poll(20));
    }

    #[test]
    fn backward_ticks_count_as_no_elapsed_time() {
        let mut throttle = notifier(10);
        assert!(throttle.notify(50));
        assert!(!throttle.notify(10));
        assert!(!throttle.poll(49));
        assert!(throttle.pending());
        assert!(throttle.poll(60));
        assert_eq!(throttle.last_fired_tick(), Some(60));
    }

    #[test]
    fn poll_without_pending_never_fires() {
        let mut throttle = notifier(10);
        assert!(!throttle.poll(0));
        assert!(throttle.notify(0));
        assert!(!throttle.poll(1_000));
        assert_eq!(throttle.last_fired_tick(), Some(0));
    }
}
