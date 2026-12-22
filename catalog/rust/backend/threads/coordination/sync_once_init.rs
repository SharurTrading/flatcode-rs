//! Thread-safe lazy fallible initialization that coalesces concurrent callers and retries errors.
//!
//! ```rust
//! use app_components::sync_once_init::SyncOnceInit;
//! let cell = SyncOnceInit::new();
//! let first = cell.get_or_try_init(|| Err::<u32, _>("temporary"));
//! assert!(first.is_err());
//! let second = cell.get_or_try_init(|| Ok::<u32, &str>(42));
//! assert!(matches!(second, Ok(value) if *value == 42));
//! ```

use std::{
    fmt,
    sync::{Arc, Condvar, Mutex, PoisonError},
};

/// Initialization mutex was poisoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitPoisoned;

impl fmt::Display for InitPoisoned {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("lazy initializer mutex is poisoned")
    }
}

impl std::error::Error for InitPoisoned {}

/// Why lazy initialization did not produce a value.
#[derive(Debug, PartialEq, Eq)]
pub enum InitError<E> {
    /// The initializer returned an error; the cell remains empty for retry.
    Failed(E),
    /// The initializer mutex was poisoned.
    Poisoned,
}

impl<E: fmt::Display> fmt::Display for InitError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Failed(cause) => write!(formatter, "lazy initialization failed: {cause}"),
            Self::Poisoned => formatter.write_str("lazy initializer mutex is poisoned"),
        }
    }
}

impl<E: std::error::Error + 'static> std::error::Error for InitError<E> {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Failed(cause) => Some(cause),
            Self::Poisoned => None,
        }
    }
}

enum State<T> {
    Empty,
    Initializing,
    Ready(Arc<T>),
}

struct InitGuard<'a, T> {
    owner: &'a SyncOnceInit<T>,
    active: bool,
}

impl<T> InitGuard<'_, T> {
    fn disarm(&mut self) {
        self.active = false;
    }
}

impl<T> Drop for InitGuard<'_, T> {
    fn drop(&mut self) {
        if !self.active {
            return;
        }
        // Reset state on unwind so waiting threads never deadlock.
        let mut state = self
            .owner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if matches!(*state, State::Initializing) {
            *state = State::Empty;
        }
        drop(state);
        self.owner.changed.notify_all();
    }
}

/// Stable alternative to `OnceLock::get_or_try_init` with singleflight waiting.
///
/// At most one initializer runs at a time. Concurrent callers wait for the active
/// attempt and reuse its `Arc<T>` on success. Returning `Err` or panicking resets
/// the cell to empty and wakes waiters so initialization can be retried.
/// Do not call `get_or_try_init` reentrantly on the same cell from inside `init`.
pub struct SyncOnceInit<T> {
    state: Mutex<State<T>>,
    changed: Condvar,
}

impl<T> Default for SyncOnceInit<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> fmt::Debug for SyncOnceInit<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self.state.lock() {
            Ok(state) => match *state {
                State::Empty => "Empty",
                State::Initializing => "Initializing",
                State::Ready(_) => "Ready",
            },
            Err(_) => "Poisoned",
        };
        formatter
            .debug_struct("SyncOnceInit")
            .field("state", &label)
            .finish_non_exhaustive()
    }
}

impl<T> SyncOnceInit<T> {
    /// Create an empty lazy initializer.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            state: Mutex::new(State::Empty),
            changed: Condvar::new(),
        }
    }

    /// Return the initialized value without running an initializer.
    ///
    /// # Errors
    /// Returns [`InitPoisoned`] if the mutex is poisoned.
    pub fn get(&self) -> Result<Option<Arc<T>>, InitPoisoned> {
        let state = self.state.lock().map_err(|_| InitPoisoned)?;
        Ok(match &*state {
            State::Ready(value) => Some(Arc::clone(value)),
            State::Empty | State::Initializing => None,
        })
    }

    /// Return the initialized value, or run `init` exclusively to populate it.
    ///
    /// Waiting callers block until the active attempt completes. On success they
    /// receive a clone of the stored `Arc<T>` without calling their own closure.
    /// On error or panic, the cell resets to empty and waiting callers are woken.
    ///
    /// # Errors
    /// Returns [`InitError::Failed`] with the initializer error or
    /// [`InitError::Poisoned`] if the mutex is poisoned.
    pub fn get_or_try_init<E>(
        &self,
        init: impl FnOnce() -> Result<T, E>,
    ) -> Result<Arc<T>, InitError<E>> {
        let mut state = self.state.lock().map_err(|_| InitError::Poisoned)?;
        loop {
            match &*state {
                State::Ready(value) => return Ok(Arc::clone(value)),
                State::Initializing => {
                    state = self.changed.wait(state).map_err(|_| InitError::Poisoned)?;
                }
                State::Empty => {
                    *state = State::Initializing;
                    drop(state);
                    break;
                }
            }
        }

        let mut guard = InitGuard {
            owner: self,
            active: true,
        };
        let result = init();

        let Ok(mut state) = self.state.lock() else {
            return Err(InitError::Poisoned);
        };
        match result {
            Ok(value) => {
                let shared = Arc::new(value);
                *state = State::Ready(Arc::clone(&shared));
                guard.disarm();
                drop(state);
                self.changed.notify_all();
                Ok(shared)
            }
            Err(error) => {
                *state = State::Empty;
                guard.disarm();
                drop(state);
                self.changed.notify_all();
                Err(InitError::Failed(error))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::thread;

    #[test]
    fn get_returns_none_until_initialized_and_reuses_same_allocation() {
        let cell = SyncOnceInit::default();
        assert_eq!(cell.get(), Ok(None));
        assert_eq!(format!("{cell:?}"), "SyncOnceInit { state: \"Empty\", .. }");

        let first = cell
            .get_or_try_init(|| Ok::<_, &str>(String::from("ready")))
            .unwrap();
        let second = cell
            .get_or_try_init(|| Err::<String, _>("must not run"))
            .unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert!(Arc::ptr_eq(&cell.get().unwrap().unwrap(), &first));
        assert_eq!(format!("{cell:?}"), "SyncOnceInit { state: \"Ready\", .. }");
    }

    #[test]
    fn retries_after_error_and_preserves_error_display_and_source() {
        #[derive(Debug, PartialEq, Eq)]
        struct Boom;
        impl fmt::Display for Boom {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("boom")
            }
        }
        impl std::error::Error for Boom {}

        let cell = SyncOnceInit::new();
        let err = cell.get_or_try_init(|| Err::<u32, _>(Boom)).unwrap_err();
        assert_eq!(err, InitError::Failed(Boom));
        assert!(err.to_string().contains("boom"));
        assert!(std::error::Error::source(&err).is_some());
        assert_eq!(cell.get(), Ok(None));

        let value = cell.get_or_try_init(|| Ok::<_, Boom>(99)).unwrap();
        assert_eq!(*value, 99);
    }

    #[test]
    fn concurrent_callers_wait_and_execute_initializer_exactly_once() {
        let cell = Arc::new(SyncOnceInit::new());
        let calls = Arc::new(AtomicUsize::new(0));
        let (started_tx, started_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();

        let leader = {
            let cell = Arc::clone(&cell);
            let calls = Arc::clone(&calls);
            thread::spawn(move || {
                cell.get_or_try_init(|| {
                    calls.fetch_add(1, Ordering::SeqCst);
                    started_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                    Ok::<_, ()>(String::from("shared"))
                })
                .unwrap()
            })
        };

        started_rx.recv().unwrap();
        let followers: Vec<_> = (0..3)
            .map(|_| {
                let cell = Arc::clone(&cell);
                let calls = Arc::clone(&calls);
                thread::spawn(move || {
                    cell.get_or_try_init(|| {
                        calls.fetch_add(1, Ordering::SeqCst);
                        Ok::<_, ()>(String::from("duplicate"))
                    })
                    .unwrap()
                })
            })
            .collect();

        thread::sleep(std::time::Duration::from_millis(10));
        assert_eq!(cell.get(), Ok(None));
        assert_eq!(
            format!("{cell:?}"),
            "SyncOnceInit { state: \"Initializing\", .. }"
        );
        release_tx.send(()).unwrap();

        let primary = leader.join().unwrap();
        for follower in followers {
            assert!(Arc::ptr_eq(&follower.join().unwrap(), &primary));
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    #[test]
    fn concurrent_follower_wakes_and_retries_when_leader_returns_error() {
        let cell = Arc::new(SyncOnceInit::new());
        let (started_tx, started_rx) = mpsc::channel();
        let (fail_tx, fail_rx) = mpsc::channel();

        let leader = {
            let cell = Arc::clone(&cell);
            thread::spawn(move || {
                cell.get_or_try_init(|| {
                    started_tx.send(()).unwrap();
                    fail_rx.recv().unwrap();
                    Err::<u32, _>("transient")
                })
            })
        };

        started_rx.recv().unwrap();
        let (follower_done_tx, follower_done_rx) = mpsc::channel();
        let follower = {
            let cell = Arc::clone(&cell);
            thread::spawn(move || {
                let value = cell.get_or_try_init(|| Ok::<_, &str>(123)).unwrap();
                follower_done_tx.send(*value).unwrap();
            })
        };

        thread::sleep(std::time::Duration::from_millis(10));
        fail_tx.send(()).unwrap();
        assert_eq!(leader.join().unwrap(), Err(InitError::Failed("transient")));
        assert_eq!(
            follower_done_rx
                .recv_timeout(std::time::Duration::from_secs(2))
                .unwrap(),
            123
        );
        follower.join().unwrap();
    }

    #[test]
    fn panicking_initializer_resets_cell_and_unblocks_waiting_caller() {
        let cell = Arc::new(SyncOnceInit::new());
        let (started_tx, started_rx) = mpsc::channel();
        let (panic_tx, panic_rx) = mpsc::channel();

        let panicker = {
            let cell = Arc::clone(&cell);
            thread::spawn(move || {
                let _ = cell.get_or_try_init(|| -> Result<u32, ()> {
                    started_tx.send(()).unwrap();
                    panic_rx.recv().unwrap();
                    panic!("initializer crashed");
                });
            })
        };

        started_rx.recv().unwrap();
        let waiter = {
            let cell = Arc::clone(&cell);
            thread::spawn(move || cell.get_or_try_init(|| Ok::<_, ()>(7)).unwrap())
        };

        thread::sleep(std::time::Duration::from_millis(10));
        panic_tx.send(()).unwrap();
        assert!(panicker.join().is_err());
        assert_eq!(*waiter.join().unwrap(), 7);
    }

    #[test]
    fn poisoned_cell_returns_typed_errors_without_panicking() {
        let cell = Arc::new(SyncOnceInit::<u32>::new());
        let poisoner = {
            let cell = Arc::clone(&cell);
            thread::spawn(move || {
                let _guard = cell.state.lock().unwrap();
                panic!("simulated lock poison");
            })
        };
        assert!(poisoner.join().is_err());

        assert_eq!(cell.get(), Err(InitPoisoned));
        assert!(InitPoisoned.to_string().contains("poisoned"));
        let err = cell
            .get_or_try_init(|| Ok::<_, std::io::Error>(1))
            .unwrap_err();
        assert!(matches!(err, InitError::Poisoned));
        assert!(std::error::Error::source(&err).is_none());
        assert!(err.to_string().contains("poisoned"));
        assert_eq!(
            format!("{cell:?}"),
            "SyncOnceInit { state: \"Poisoned\", .. }"
        );
    }
}
