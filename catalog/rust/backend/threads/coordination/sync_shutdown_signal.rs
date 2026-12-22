//! Monotonic, blocking shutdown signal for synchronous thread-based workers.

use std::{
    fmt,
    sync::{Arc, Condvar, Mutex, PoisonError},
    time::Duration,
};

/// Requested shutdown phase ordered monotonically by severity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ShutdownMode {
    /// Accept and process new work.
    Running,
    /// Stop accepting new work and finish accepted items.
    Drain,
    /// Cancel active work and stop immediately.
    Abort,
}

struct State {
    mode: ShutdownMode,
    triggers: usize,
}

struct Shared {
    state: Mutex<State>,
    changed: Condvar,
}

impl Shared {
    fn lock_unpoisoned(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Create a linked shutdown controller and listener starting in [`ShutdownMode::Running`].
///
/// Dropping every [`SyncShutdownTrigger`] escalates the signal to [`ShutdownMode::Abort`]
/// so listeners never block indefinitely.
#[must_use]
pub fn sync_shutdown_signal() -> (SyncShutdownTrigger, SyncShutdownListener) {
    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            mode: ShutdownMode::Running,
            triggers: 1,
        }),
        changed: Condvar::new(),
    });
    (
        SyncShutdownTrigger {
            shared: Arc::clone(&shared),
        },
        SyncShutdownListener { shared },
    )
}

/// Controller that escalates shutdown monotonically from `Running` to `Drain` to `Abort`.
pub struct SyncShutdownTrigger {
    shared: Arc<Shared>,
}

impl SyncShutdownTrigger {
    /// Request graceful drain unless abort has already been requested.
    pub fn drain(&self) {
        let mut state = self.shared.lock_unpoisoned();
        if state.mode == ShutdownMode::Running {
            state.mode = ShutdownMode::Drain;
            drop(state);
            self.shared.changed.notify_all();
        }
    }

    /// Escalate immediately to abort. Cannot revert to drain or running.
    pub fn abort(&self) {
        let mut state = self.shared.lock_unpoisoned();
        if state.mode != ShutdownMode::Abort {
            state.mode = ShutdownMode::Abort;
            drop(state);
            self.shared.changed.notify_all();
        }
    }
}

impl Clone for SyncShutdownTrigger {
    fn clone(&self) -> Self {
        let mut state = self.shared.lock_unpoisoned();
        state.triggers = state.triggers.saturating_add(1);
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl Drop for SyncShutdownTrigger {
    fn drop(&mut self) {
        let mut state = self.shared.lock_unpoisoned();
        state.triggers = state.triggers.saturating_sub(1);
        if state.triggers == 0 && state.mode != ShutdownMode::Abort {
            state.mode = ShutdownMode::Abort;
            drop(state);
            self.shared.changed.notify_all();
        }
    }
}

impl fmt::Debug for SyncShutdownTrigger {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SyncShutdownTrigger")
            .finish_non_exhaustive()
    }
}

/// Thread-safe listener observing monotonic shutdown transitions.
#[derive(Clone)]
pub struct SyncShutdownListener {
    shared: Arc<Shared>,
}

impl fmt::Debug for SyncShutdownListener {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SyncShutdownListener")
            .field("mode", &self.mode())
            .finish()
    }
}

impl SyncShutdownListener {
    /// Read the current shutdown phase. Poisoned state fails safe as [`ShutdownMode::Abort`].
    #[must_use]
    pub fn mode(&self) -> ShutdownMode {
        self.shared
            .state
            .lock()
            .map_or(ShutdownMode::Abort, |state| state.mode)
    }

    /// Block until drain or abort is observed.
    #[must_use]
    pub fn wait_for_shutdown(&self) -> ShutdownMode {
        let Ok(mut state) = self.shared.state.lock() else {
            return ShutdownMode::Abort;
        };
        while state.mode == ShutdownMode::Running {
            let Ok(next) = self.shared.changed.wait(state) else {
                return ShutdownMode::Abort;
            };
            state = next;
        }
        state.mode
    }

    /// Block until abort is observed (or all controllers drop).
    pub fn wait_for_abort(&self) {
        let Ok(mut state) = self.shared.state.lock() else {
            return;
        };
        while state.mode != ShutdownMode::Abort {
            let Ok(next) = self.shared.changed.wait(state) else {
                return;
            };
            state = next;
        }
    }

    /// Wait up to `timeout` for shutdown via [`Condvar::wait_timeout_while`].
    ///
    /// Returns [`ShutdownMode::Running`] if the deadline expires first.
    #[must_use]
    pub fn wait_for_shutdown_timeout(&self, timeout: Duration) -> ShutdownMode {
        let Ok(state) = self.shared.state.lock() else {
            return ShutdownMode::Abort;
        };
        if state.mode != ShutdownMode::Running || timeout.is_zero() {
            return state.mode;
        }
        let Ok((state, _)) = self
            .shared
            .changed
            .wait_timeout_while(state, timeout, |current| {
                current.mode == ShutdownMode::Running
            })
        else {
            return ShutdownMode::Abort;
        };
        state.mode
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;

    #[test]
    fn escalation_is_monotonic_and_never_reverts() {
        let (trigger, listener) = sync_shutdown_signal();
        assert_eq!(listener.mode(), ShutdownMode::Running);

        trigger.drain();
        assert_eq!(listener.mode(), ShutdownMode::Drain);

        trigger.abort();
        assert_eq!(listener.mode(), ShutdownMode::Abort);

        trigger.drain();
        assert_eq!(listener.mode(), ShutdownMode::Abort);
    }

    #[test]
    fn dropping_all_triggers_escalates_to_abort_and_wakes_listeners() {
        let (trigger, listener) = sync_shutdown_signal();
        let cloned = trigger.clone();

        let waiter = {
            let listener = listener.clone();
            thread::spawn(move || {
                listener.wait_for_abort();
                listener.mode()
            })
        };

        drop(trigger);
        assert_eq!(listener.mode(), ShutdownMode::Running);

        drop(cloned);
        assert_eq!(waiter.join().unwrap(), ShutdownMode::Abort);
        assert_eq!(listener.mode(), ShutdownMode::Abort);
    }

    #[test]
    fn drain_wakes_wait_for_shutdown_while_wait_for_abort_keeps_waiting() {
        let (trigger, listener) = sync_shutdown_signal();
        let (abort_done_tx, abort_done_rx) = std::sync::mpsc::channel();
        let drain_waiter = {
            let listener = listener.clone();
            thread::spawn(move || listener.wait_for_shutdown())
        };
        let abort_waiter = {
            let listener = listener.clone();
            thread::spawn(move || {
                listener.wait_for_abort();
                abort_done_tx.send(listener.mode()).unwrap();
            })
        };

        trigger.drain();
        assert_eq!(drain_waiter.join().unwrap(), ShutdownMode::Drain);
        assert_eq!(listener.mode(), ShutdownMode::Drain);
        assert!(
            abort_done_rx
                .recv_timeout(Duration::from_millis(20))
                .is_err()
        );

        trigger.abort();
        abort_waiter.join().unwrap();
        assert_eq!(abort_done_rx.recv().unwrap(), ShutdownMode::Abort);
    }

    #[test]
    fn broadcasts_drain_abort_and_trigger_drop_to_multiple_waiters() {
        let (trigger, listener) = sync_shutdown_signal();
        let drain_waiters: Vec<_> = (0..3)
            .map(|_| {
                let l = listener.clone();
                thread::spawn(move || l.wait_for_shutdown())
            })
            .collect();
        let abort_waiters: Vec<_> = (0..3)
            .map(|_| {
                let l = listener.clone();
                thread::spawn(move || {
                    l.wait_for_abort();
                    l.mode()
                })
            })
            .collect();

        trigger.drain();
        for waiter in drain_waiters {
            assert_eq!(waiter.join().unwrap(), ShutdownMode::Drain);
        }

        // Dropping the last trigger after drain escalates to Abort for all waiters.
        drop(trigger);
        for waiter in abort_waiters {
            assert_eq!(waiter.join().unwrap(), ShutdownMode::Abort);
        }
        assert_eq!(listener.mode(), ShutdownMode::Abort);
    }

    #[test]
    fn poisoned_signal_fails_safe_as_abort() {
        let (trigger, listener) = sync_shutdown_signal();
        let poisoner = {
            let shared = Arc::clone(&listener.shared);
            thread::spawn(move || {
                let _guard = shared.state.lock().unwrap();
                panic!("simulated panic while holding lock");
            })
        };
        assert!(poisoner.join().is_err());

        assert_eq!(listener.mode(), ShutdownMode::Abort);
        assert_eq!(listener.wait_for_shutdown(), ShutdownMode::Abort);
        listener.wait_for_abort();
        assert_eq!(
            listener.wait_for_shutdown_timeout(Duration::from_millis(5)),
            ShutdownMode::Abort
        );
        trigger.drain();
        trigger.abort();
        drop(trigger);
    }

    #[test]
    fn wait_for_shutdown_timeout_returns_running_on_expiry_and_drain_when_signalled() {
        let (trigger, listener) = sync_shutdown_signal();
        assert_eq!(
            listener.wait_for_shutdown_timeout(Duration::ZERO),
            ShutdownMode::Running
        );
        assert_eq!(
            listener.wait_for_shutdown_timeout(Duration::from_millis(10)),
            ShutdownMode::Running
        );

        let signaller = {
            let trigger = trigger.clone();
            thread::spawn(move || {
                trigger.drain();
            })
        };
        assert_eq!(
            listener.wait_for_shutdown_timeout(Duration::from_secs(2)),
            ShutdownMode::Drain
        );
        signaller.join().unwrap();
        assert_eq!(
            listener.wait_for_shutdown_timeout(Duration::ZERO),
            ShutdownMode::Drain
        );

        let aborter = {
            let (t2, l2) = sync_shutdown_signal();
            let j = thread::spawn(move || {
                t2.abort();
            });
            assert_eq!(
                l2.wait_for_shutdown_timeout(Duration::from_secs(2)),
                ShutdownMode::Abort
            );
            j
        };
        aborter.join().unwrap();
        drop(trigger);
    }
}
