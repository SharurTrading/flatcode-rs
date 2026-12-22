//! A synchronized latest-value cell whose waiters block for the next version.

use std::fmt;
use std::sync::{Condvar, Mutex};
use std::time::Duration;

/// The watch mutex was poisoned by a panicked holder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatchPoisoned;

impl fmt::Display for WatchPoisoned {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("watch mutex is poisoned")
    }
}

impl std::error::Error for WatchPoisoned {}

/// Why waiting for a newer version produced no value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaitForVersionError {
    /// The timeout elapsed before a newer version was sent.
    TimedOut,
    /// The watch mutex was poisoned by a panicked holder.
    Poisoned,
}

impl fmt::Display for WaitForVersionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimedOut => formatter.write_str("timed out waiting for a newer version"),
            Self::Poisoned => formatter.write_str("watch mutex is poisoned"),
        }
    }
}

impl std::error::Error for WaitForVersionError {}

/// Shares one clonable value across threads with a version counter.
///
/// Senders replace the value and bump the version, waking every
/// waiter; waiters block until the version passes the one they last
/// saw. Only the latest value is kept, so a slow waiter may skip
/// intermediate versions and observes the newest instead. Versions
/// saturate at `u64::MAX` rather than wrapping, after which no wait
/// for a newer version can succeed. Poison is reported, never
/// recovered silently, matching the synchronized queue convention.
///
/// ```
/// use app_components::sync_watch::SyncWatch;
/// let watch = SyncWatch::new(0_u64);
/// assert_eq!(watch.get(), Ok((0, 0)));
/// assert_eq!(watch.send(41), Ok(1));
/// assert_eq!(watch.get(), Ok((41, 1)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct SyncWatch<T: Clone> {
    state: Mutex<(T, u64)>,
    changed: Condvar,
}

impl<T: Clone> SyncWatch<T> {
    /// Creates a watch holding `initial` at version 0.
    #[must_use]
    pub fn new(initial: T) -> Self {
        Self {
            state: Mutex::new((initial, 0)),
            changed: Condvar::new(),
        }
    }

    /// Replaces the value, bumps the version, and wakes all waiters.
    ///
    /// Returns the new version, saturating at `u64::MAX`.
    ///
    /// # Errors
    /// Returns [`WatchPoisoned`] without changing the value when the
    /// mutex is poisoned.
    pub fn send(&self, value: T) -> Result<u64, WatchPoisoned> {
        let Ok(mut state) = self.state.lock() else {
            return Err(WatchPoisoned);
        };
        state.0 = value;
        state.1 = state.1.saturating_add(1);
        let version = state.1;
        drop(state);
        self.changed.notify_all();
        Ok(version)
    }

    /// Returns a clone of the current value and its version.
    ///
    /// # Errors
    /// Returns [`WatchPoisoned`] when the mutex is poisoned.
    pub fn get(&self) -> Result<(T, u64), WatchPoisoned> {
        let Ok(state) = self.state.lock() else {
            return Err(WatchPoisoned);
        };
        Ok((state.0.clone(), state.1))
    }

    /// Returns the current version without cloning the value.
    ///
    /// # Errors
    /// Returns [`WatchPoisoned`] when the mutex is poisoned.
    pub fn version(&self) -> Result<u64, WatchPoisoned> {
        let Ok(state) = self.state.lock() else {
            return Err(WatchPoisoned);
        };
        Ok(state.1)
    }

    /// Waits up to `timeout` for a version newer than `after_version`.
    ///
    /// Returns immediately when the current version is already newer.
    /// The returned value is the latest one, which may be several
    /// versions past `after_version` if sends raced ahead.
    ///
    /// # Errors
    /// Returns [`WaitForVersionError::TimedOut`] when the timeout
    /// elapses first, or [`WaitForVersionError::Poisoned`] when the
    /// mutex is poisoned.
    pub fn wait_for_version(
        &self,
        after_version: u64,
        timeout: Duration,
    ) -> Result<(T, u64), WaitForVersionError> {
        let state = self
            .state
            .lock()
            .map_err(|_| WaitForVersionError::Poisoned)?;
        let (state, _) = self
            .changed
            .wait_timeout_while(state, timeout, |state| state.1 <= after_version)
            .map_err(|_| WaitForVersionError::Poisoned)?;
        if state.1 > after_version {
            Ok((state.0.clone(), state.1))
        } else {
            Err(WaitForVersionError::TimedOut)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn initial_value_is_version_zero() {
        let watch = SyncWatch::new("ready");
        assert_eq!(watch.get(), Ok(("ready", 0)));
        assert_eq!(watch.version(), Ok(0));
    }

    #[test]
    fn send_replaces_the_value_and_bumps_the_version() {
        let watch = SyncWatch::new(0_u64);
        assert_eq!(watch.send(10), Ok(1));
        assert_eq!(watch.send(20), Ok(2));
        assert_eq!(watch.get(), Ok((20, 2)));
        assert_eq!(watch.version(), Ok(2));
    }

    #[test]
    fn wait_returns_immediately_when_already_newer() {
        let watch = SyncWatch::new(0_u64);
        assert_eq!(watch.send(7), Ok(1));
        assert_eq!(watch.wait_for_version(0, Duration::ZERO), Ok((7, 1)));
    }

    #[test]
    fn wait_times_out_when_no_newer_version_arrives() {
        let watch = SyncWatch::new(0_u64);
        assert_eq!(
            watch.wait_for_version(0, Duration::from_millis(20)),
            Err(WaitForVersionError::TimedOut)
        );
        assert_eq!(
            watch.wait_for_version(9, Duration::from_millis(20)),
            Err(WaitForVersionError::TimedOut)
        );
    }

    #[test]
    fn a_blocked_waiter_wakes_with_the_sent_value() -> Result<(), Box<dyn std::error::Error>> {
        let watch = Arc::new(SyncWatch::new(0_u64));
        let waiter = Arc::clone(&watch);
        let handle = thread::spawn(move || waiter.wait_for_version(0, Duration::from_secs(5)));
        assert_eq!(watch.send(99), Ok(1));
        let joined = handle
            .join()
            .map_err(|_| "waiter thread panicked".to_owned())?;
        assert_eq!(joined, Ok((99, 1)));
        Ok(())
    }

    #[test]
    fn a_waiter_for_a_future_version_ignores_earlier_sends()
    -> Result<(), Box<dyn std::error::Error>> {
        let watch = Arc::new(SyncWatch::new(0_u64));
        let waiter = Arc::clone(&watch);
        let (started, waiting) = std::sync::mpsc::channel();
        let handle = thread::spawn(move || {
            started.send(())?;
            Ok::<_, std::sync::mpsc::SendError<()>>(
                waiter.wait_for_version(1, Duration::from_secs(5)),
            )
        });
        waiting.recv()?;
        assert_eq!(watch.send(1), Ok(1));
        thread::sleep(Duration::from_millis(20));
        assert_eq!(watch.send(2), Ok(2));
        let joined = handle
            .join()
            .map_err(|_| "waiter thread panicked".to_owned())??;
        assert_eq!(joined, Ok((2, 2)));
        Ok(())
    }

    #[test]
    fn a_slow_waiter_observes_the_latest_value_not_each_send() {
        let watch = SyncWatch::new(0_u64);
        assert_eq!(watch.send(1), Ok(1));
        assert_eq!(watch.send(2), Ok(2));
        assert_eq!(watch.send(3), Ok(3));
        assert_eq!(
            watch.wait_for_version(0, Duration::from_secs(1)),
            Ok((3, 3))
        );
    }
}
