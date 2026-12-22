//! Fair, closeable, weighted synchronous counting semaphore with scoped permits.

use std::{
    collections::VecDeque,
    fmt,
    num::NonZeroUsize,
    sync::{Condvar, Mutex, PoisonError},
    time::Duration,
};

/// Why semaphore permit acquisition failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquireError {
    /// Not enough capacity was immediately available (or earlier waiters are ahead).
    WouldBlock,
    /// Timeout elapsed before the requested units became available.
    TimedOut,
    /// Requested permit weight exceeds the semaphore's configured limit.
    ExceedsLimit {
        /// Requested units.
        requested: usize,
        /// Configured total capacity.
        limit: usize,
    },
    /// Semaphore was closed to new acquisitions.
    Closed,
    /// Internal ticket counter is exhausted.
    Exhausted,
    /// Semaphore mutex was poisoned.
    Poisoned,
}

impl fmt::Display for AcquireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::WouldBlock => formatter.write_str("semaphore capacity is currently unavailable"),
            Self::TimedOut => formatter.write_str("timed out waiting for semaphore capacity"),
            Self::ExceedsLimit { requested, limit } => {
                write!(
                    formatter,
                    "requested {requested} units exceeds limit {limit}"
                )
            }
            Self::Closed => formatter.write_str("semaphore is closed"),
            Self::Exhausted => formatter.write_str("semaphore ticket counter is exhausted"),
            Self::Poisoned => formatter.write_str("semaphore mutex is poisoned"),
        }
    }
}

impl std::error::Error for AcquireError {}

struct State {
    limit: usize,
    available: usize,
    closed: bool,
    next_ticket: u64,
    waiters: VecDeque<u64>,
}

impl State {
    fn remove_waiter(&mut self, ticket: u64) -> bool {
        if let Some(pos) = self.waiters.iter().position(|&id| id == ticket) {
            self.waiters.remove(pos);
            return true;
        }
        false
    }
}

/// Scoped permit reservation released automatically on drop.
///
/// Dropping the permit restores its units and wakes waiting threads.
/// Forgetting the permit permanently holds its capacity.
pub struct SyncPermit<'a> {
    owner: &'a SyncSemaphore,
    units: NonZeroUsize,
}

impl SyncPermit<'_> {
    /// Number of capacity units held by this permit.
    #[must_use]
    pub const fn units(&self) -> NonZeroUsize {
        self.units
    }
}

impl fmt::Debug for SyncPermit<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SyncPermit")
            .field("units", &self.units)
            .finish_non_exhaustive()
    }
}

impl Drop for SyncPermit<'_> {
    fn drop(&mut self) {
        let mut state = self
            .owner
            .state
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        state.available = state
            .available
            .saturating_add(self.units.get())
            .min(state.limit);
        drop(state);
        self.owner.changed.notify_all();
    }
}

/// Thread-safe, FIFO-fair weighted counting semaphore built on `std::sync`.
///
/// Unlike a naive semaphore, queued waiters are served strictly in arrival order so
/// small requests cannot starve a large weighted request.
pub struct SyncSemaphore {
    state: Mutex<State>,
    changed: Condvar,
}

impl fmt::Debug for SyncSemaphore {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.state.lock() {
            Ok(state) => formatter
                .debug_struct("SyncSemaphore")
                .field("limit", &state.limit)
                .field("available", &state.available)
                .field("closed", &state.closed)
                .field("waiters", &state.waiters.len())
                .finish_non_exhaustive(),
            Err(_) => formatter
                .debug_struct("SyncSemaphore")
                .field("state", &"Poisoned")
                .finish_non_exhaustive(),
        }
    }
}

impl SyncSemaphore {
    /// Create an open semaphore with `limit` total units.
    #[must_use]
    pub const fn new(limit: usize) -> Self {
        Self {
            state: Mutex::new(State {
                limit,
                available: limit,
                closed: false,
                next_ticket: 0,
                waiters: VecDeque::new(),
            }),
            changed: Condvar::new(),
        }
    }

    /// Configured total unit capacity.
    ///
    /// # Errors
    /// Returns [`AcquireError::Poisoned`] if the mutex is poisoned.
    pub fn limit(&self) -> Result<usize, AcquireError> {
        Ok(self.state.lock().map_err(|_| AcquireError::Poisoned)?.limit)
    }

    /// Currently unreserved units.
    ///
    /// # Errors
    /// Returns [`AcquireError::Poisoned`] if the mutex is poisoned.
    pub fn available(&self) -> Result<usize, AcquireError> {
        Ok(self
            .state
            .lock()
            .map_err(|_| AcquireError::Poisoned)?
            .available)
    }

    /// Whether the semaphore has been closed to new acquisitions.
    ///
    /// # Errors
    /// Returns [`AcquireError::Poisoned`] if the mutex is poisoned.
    pub fn is_closed(&self) -> Result<bool, AcquireError> {
        Ok(self
            .state
            .lock()
            .map_err(|_| AcquireError::Poisoned)?
            .closed)
    }

    /// Close admission and wake all waiting callers with [`AcquireError::Closed`].
    ///
    /// Existing permits remain valid and release normally when dropped.
    ///
    /// # Errors
    /// Returns [`AcquireError::Poisoned`] if the mutex is poisoned.
    pub fn close(&self) -> Result<(), AcquireError> {
        let mut state = self.state.lock().map_err(|_| AcquireError::Poisoned)?;
        state.closed = true;
        state.waiters.clear();
        drop(state);
        self.changed.notify_all();
        Ok(())
    }

    fn try_claim_immediate(state: &mut State, units: NonZeroUsize) -> Result<(), AcquireError> {
        if state.closed {
            return Err(AcquireError::Closed);
        }
        let requested = units.get();
        if requested > state.limit {
            return Err(AcquireError::ExceedsLimit {
                requested,
                limit: state.limit,
            });
        }
        if state.waiters.is_empty() && state.available >= requested {
            state.available = state.available.saturating_sub(requested);
            return Ok(());
        }
        Err(AcquireError::WouldBlock)
    }

    fn enqueue_ticket(state: &mut State) -> Result<u64, AcquireError> {
        let next = state
            .next_ticket
            .checked_add(1)
            .ok_or(AcquireError::Exhausted)?;
        let ticket = state.next_ticket;
        state.next_ticket = next;
        state.waiters.push_back(ticket);
        Ok(ticket)
    }

    /// Attempt to reserve `units` without blocking or jumping ahead of waiters.
    ///
    /// # Errors
    /// Returns `WouldBlock`, `Closed`, `ExceedsLimit`, or `Poisoned`.
    pub fn try_acquire(&self, units: NonZeroUsize) -> Result<SyncPermit<'_>, AcquireError> {
        let mut state = self.state.lock().map_err(|_| AcquireError::Poisoned)?;
        Self::try_claim_immediate(&mut state, units)?;
        Ok(SyncPermit { owner: self, units })
    }

    /// Reserve `units`, waiting in FIFO order until capacity is available or closed.
    ///
    /// # Errors
    /// Returns `ExceedsLimit`, `Closed`, `Exhausted`, or `Poisoned`.
    pub fn acquire(&self, units: NonZeroUsize) -> Result<SyncPermit<'_>, AcquireError> {
        let mut state = self.state.lock().map_err(|_| AcquireError::Poisoned)?;
        match Self::try_claim_immediate(&mut state, units) {
            Ok(()) => return Ok(SyncPermit { owner: self, units }),
            Err(AcquireError::WouldBlock) => {}
            Err(error) => return Err(error),
        }

        let ticket = Self::enqueue_ticket(&mut state)?;
        let requested = units.get();
        loop {
            if state.closed {
                state.remove_waiter(ticket);
                return Err(AcquireError::Closed);
            }
            if state.waiters.front() == Some(&ticket) && state.available >= requested {
                state.waiters.pop_front();
                state.available = state.available.saturating_sub(requested);
                drop(state);
                self.changed.notify_all();
                return Ok(SyncPermit { owner: self, units });
            }
            state = self
                .changed
                .wait(state)
                .map_err(|_| AcquireError::Poisoned)?;
        }
    }

    /// Reserve `units`, waiting in FIFO order up to `timeout`.
    ///
    /// On timeout, removes the caller from the queue and wakes remaining waiters so
    /// a smaller request behind it is never stalled.
    ///
    /// # Errors
    /// Returns `TimedOut`, `ExceedsLimit`, `Closed`, `Exhausted`, or `Poisoned`.
    pub fn acquire_timeout(
        &self,
        units: NonZeroUsize,
        timeout: Duration,
    ) -> Result<SyncPermit<'_>, AcquireError> {
        let mut state = self.state.lock().map_err(|_| AcquireError::Poisoned)?;
        match Self::try_claim_immediate(&mut state, units) {
            Ok(()) => return Ok(SyncPermit { owner: self, units }),
            Err(AcquireError::WouldBlock) => {}
            Err(error) => return Err(error),
        }
        if timeout.is_zero() {
            return Err(AcquireError::TimedOut);
        }

        let ticket = Self::enqueue_ticket(&mut state)?;
        let requested = units.get();
        let Ok((mut state, _)) = self.changed.wait_timeout_while(state, timeout, |current| {
            let ready = current.waiters.front() == Some(&ticket) && current.available >= requested;
            !current.closed && !ready
        }) else {
            return Err(AcquireError::Poisoned);
        };

        if state.closed {
            state.remove_waiter(ticket);
            return Err(AcquireError::Closed);
        }
        if state.waiters.front() == Some(&ticket) && state.available >= requested {
            state.waiters.pop_front();
            state.available = state.available.saturating_sub(requested);
            drop(state);
            self.changed.notify_all();
            return Ok(SyncPermit { owner: self, units });
        }
        let removed = state.remove_waiter(ticket);
        drop(state);
        if removed {
            self.changed.notify_all();
        }
        Err(AcquireError::TimedOut)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::{
            Arc,
            atomic::{AtomicUsize, Ordering},
            mpsc,
        },
        thread,
    };

    fn nz(value: usize) -> NonZeroUsize {
        NonZeroUsize::new(value).unwrap()
    }

    fn wait_for_waiters(sem: &SyncSemaphore, expected: usize) {
        for _ in 0..500 {
            if sem.state.lock().unwrap().waiters.len() >= expected {
                return;
            }
            thread::sleep(Duration::from_millis(2));
        }
        panic!("timed out waiting for {expected} queued semaphore waiters");
    }

    #[test]
    fn rejects_requests_exceeding_limit_and_restores_units_on_drop() {
        let zero = SyncSemaphore::new(0);
        assert_eq!(
            zero.try_acquire(nz(1)).unwrap_err(),
            AcquireError::ExceedsLimit {
                requested: 1,
                limit: 0
            }
        );

        let sem = SyncSemaphore::new(4);
        assert_eq!(sem.limit(), Ok(4));
        assert_eq!(sem.available(), Ok(4));
        assert!(format!("{sem:?}").contains("available: 4"));
        assert_eq!(
            sem.try_acquire(nz(5)).unwrap_err(),
            AcquireError::ExceedsLimit {
                requested: 5,
                limit: 4
            }
        );
        assert_eq!(
            sem.acquire(nz(5)).unwrap_err(),
            AcquireError::ExceedsLimit {
                requested: 5,
                limit: 4
            }
        );

        let first = sem.try_acquire(nz(3)).unwrap();
        assert_eq!(first.units(), nz(3));
        assert_eq!(sem.available(), Ok(1));
        assert_eq!(
            sem.try_acquire(nz(2)).unwrap_err(),
            AcquireError::WouldBlock
        );
        drop(first);
        assert_eq!(sem.available(), Ok(4));
    }

    #[test]
    fn fifo_queue_prevents_small_request_from_starving_large_waiter() {
        let sem = Arc::new(SyncSemaphore::new(4));
        let held = sem.try_acquire(nz(2)).unwrap();

        let (large_waiting_tx, large_waiting_rx) = mpsc::channel();
        let (large_got_tx, large_got_rx) = mpsc::channel();
        let large = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                large_waiting_tx.send(()).unwrap();
                let permit = sem.acquire(nz(4)).unwrap();
                large_got_tx.send(()).unwrap();
                assert_eq!(permit.units(), nz(4));
            })
        };

        large_waiting_rx.recv().unwrap();
        wait_for_waiters(&sem, 1);

        // Even though 2 units are free, a new 1-unit caller must not jump ahead.
        assert_eq!(
            sem.try_acquire(nz(1)).unwrap_err(),
            AcquireError::WouldBlock
        );
        drop(held);
        large_got_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        large.join().unwrap();
        assert_eq!(sem.available(), Ok(4));
    }

    #[test]
    fn partial_claim_wakes_next_waiter_when_remaining_capacity_suffices() {
        let sem = Arc::new(SyncSemaphore::new(4));
        let held = sem.try_acquire(nz(4)).unwrap();

        let (first_got_tx, first_got_rx) = mpsc::channel();
        let (second_got_tx, second_got_rx) = mpsc::channel();
        let first = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                let permit = sem.acquire(nz(2)).unwrap();
                first_got_tx.send(()).unwrap();
                // Keep first permit held until second waiter has already acquired.
                second_got_rx.recv_timeout(Duration::from_secs(2)).unwrap();
                drop(permit);
            })
        };
        wait_for_waiters(&sem, 1);

        let second = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                let _permit = sem.acquire(nz(2)).unwrap();
                second_got_tx.send(()).unwrap();
            })
        };
        wait_for_waiters(&sem, 2);

        drop(held);
        first_got_rx.recv_timeout(Duration::from_secs(2)).unwrap();
        second.join().unwrap();
        first.join().unwrap();
        assert_eq!(sem.available(), Ok(4));
    }

    #[test]
    fn timed_out_front_waiter_wakes_smaller_waiter_behind_it() {
        let sem = Arc::new(SyncSemaphore::new(4));
        let held = sem.try_acquire(nz(2)).unwrap();

        let (front_tx, front_rx) = mpsc::channel();
        let front = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                front_tx.send(()).unwrap();
                sem.acquire_timeout(nz(4), Duration::from_millis(80))
                    .unwrap_err()
            })
        };
        front_rx.recv().unwrap();
        wait_for_waiters(&sem, 1);

        let (behind_tx, behind_rx) = mpsc::channel();
        let behind = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                behind_tx.send(()).unwrap();
                let permit = sem.acquire_timeout(nz(2), Duration::from_secs(2)).unwrap();
                assert_eq!(permit.units(), nz(2));
            })
        };
        behind_rx.recv().unwrap();
        wait_for_waiters(&sem, 2);

        assert_eq!(front.join().unwrap(), AcquireError::TimedOut);
        behind.join().unwrap();
        drop(held);
        assert_eq!(sem.available(), Ok(4));
    }

    #[test]
    fn close_wakes_waiting_callers_while_active_permits_release_cleanly() {
        let sem = Arc::new(SyncSemaphore::new(1));
        let held = sem.try_acquire(nz(1)).unwrap();

        let (entered_tx, entered_rx) = mpsc::channel();
        let waiter = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                entered_tx.send(()).unwrap();
                sem.acquire(nz(1)).unwrap_err()
            })
        };
        let timeout_waiter = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                sem.acquire_timeout(nz(1), Duration::from_secs(2))
                    .unwrap_err()
            })
        };
        entered_rx.recv().unwrap();
        wait_for_waiters(&sem, 2);

        sem.close().unwrap();
        assert!(sem.is_closed().unwrap());
        assert_eq!(waiter.join().unwrap(), AcquireError::Closed);
        assert_eq!(timeout_waiter.join().unwrap(), AcquireError::Closed);
        assert_eq!(sem.try_acquire(nz(1)).unwrap_err(), AcquireError::Closed);
        assert_eq!(
            sem.acquire_timeout(nz(1), Duration::ZERO).unwrap_err(),
            AcquireError::Closed
        );
        drop(held);
        assert_eq!(sem.available(), Ok(1));
    }

    #[test]
    fn ticket_exhaustion_returns_exhausted_without_wrapping() {
        let sem = SyncSemaphore::new(1);
        let held = sem.try_acquire(nz(1)).unwrap();
        sem.state.lock().unwrap().next_ticket = u64::MAX;

        assert_eq!(sem.acquire(nz(1)).unwrap_err(), AcquireError::Exhausted);
        assert_eq!(
            sem.acquire_timeout(nz(1), Duration::from_millis(10))
                .unwrap_err(),
            AcquireError::Exhausted
        );
        drop(held);
    }

    #[test]
    fn zero_timeout_succeeds_when_free_and_times_out_when_busy() {
        let sem = SyncSemaphore::new(1);
        let permit = sem.acquire_timeout(nz(1), Duration::ZERO).unwrap();
        assert_eq!(
            sem.acquire_timeout(nz(1), Duration::ZERO).unwrap_err(),
            AcquireError::TimedOut
        );
        drop(permit);
    }

    #[test]
    fn poisoned_semaphore_returns_typed_errors_and_displays_each_reason() {
        let sem = Arc::new(SyncSemaphore::new(2));
        let poisoner = {
            let sem = Arc::clone(&sem);
            thread::spawn(move || {
                let _guard = sem.state.lock().unwrap();
                panic!("simulated lock poison");
            })
        };
        assert!(poisoner.join().is_err());

        assert_eq!(sem.limit(), Err(AcquireError::Poisoned));
        assert_eq!(sem.available(), Err(AcquireError::Poisoned));
        assert_eq!(sem.is_closed(), Err(AcquireError::Poisoned));
        assert_eq!(sem.close(), Err(AcquireError::Poisoned));
        assert_eq!(sem.try_acquire(nz(1)).unwrap_err(), AcquireError::Poisoned);
        assert_eq!(sem.acquire(nz(1)).unwrap_err(), AcquireError::Poisoned);
        assert_eq!(
            sem.acquire_timeout(nz(1), Duration::from_millis(5))
                .unwrap_err(),
            AcquireError::Poisoned
        );

        for (err, needle) in [
            (AcquireError::WouldBlock, "unavailable"),
            (AcquireError::TimedOut, "timed out"),
            (
                AcquireError::ExceedsLimit {
                    requested: 3,
                    limit: 2,
                },
                "exceeds limit",
            ),
            (AcquireError::Closed, "closed"),
            (AcquireError::Exhausted, "exhausted"),
            (AcquireError::Poisoned, "poisoned"),
        ] {
            assert!(err.to_string().contains(needle));
        }
    }

    #[test]
    fn concurrent_threads_never_exceed_configured_capacity() {
        let sem = Arc::new(SyncSemaphore::new(3));
        let active = Arc::new(AtomicUsize::new(0));
        let peak = Arc::new(AtomicUsize::new(0));

        let workers: Vec<_> = (0..8)
            .map(|_| {
                let sem = Arc::clone(&sem);
                let active = Arc::clone(&active);
                let peak = Arc::clone(&peak);
                thread::spawn(move || {
                    for _ in 0..10 {
                        let _permit = sem.acquire(nz(1)).unwrap();
                        let current = active.fetch_add(1, Ordering::SeqCst).saturating_add(1);
                        peak.fetch_max(current, Ordering::SeqCst);
                        thread::yield_now();
                        active.fetch_sub(1, Ordering::SeqCst);
                    }
                })
            })
            .collect();

        for worker in workers {
            worker.join().unwrap();
        }
        assert!(peak.load(Ordering::SeqCst) <= 3);
        assert_eq!(active.load(Ordering::SeqCst), 0);
        assert_eq!(sem.available(), Ok(3));
    }
}
