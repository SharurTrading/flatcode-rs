//! Zero-capacity synchronous handoff: a send completes only when a receiver takes the item.

use std::{
    fmt,
    sync::{Condvar, Mutex},
    time::Duration,
};

/// Why a send did not complete; preserves ownership for retry or fallback handling.
pub enum RendezvousError<T> {
    /// No receiver took the item before the deadline; it was retracted.
    TimedOut(T),
    /// A rendezvous mutex was poisoned by a panicked holder.
    Poisoned(T),
}

impl<T> RendezvousError<T> {
    /// Recover the undelivered owned item.
    #[must_use]
    pub fn into_item(self) -> T {
        match self {
            Self::TimedOut(item) | Self::Poisoned(item) => item,
        }
    }
}

impl<T> fmt::Debug for RendezvousError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::TimedOut(_) => "TimedOut",
            Self::Poisoned(_) => "Poisoned",
        };
        formatter.debug_struct(name).finish_non_exhaustive()
    }
}

impl<T> fmt::Display for RendezvousError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TimedOut(_) => "timed out waiting for a rendezvous receiver",
            Self::Poisoned(_) => "rendezvous mutex is poisoned",
        })
    }
}

impl<T> std::error::Error for RendezvousError<T> {}

/// Why a receive did not produce an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecvError {
    /// No sender placed an item before the deadline.
    TimedOut,
    /// The rendezvous mutex was poisoned by a panicked holder.
    Poisoned,
}

impl fmt::Display for RecvError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::TimedOut => "timed out waiting for a rendezvous sender",
            Self::Poisoned => "rendezvous mutex is poisoned",
        })
    }
}

impl std::error::Error for RecvError {}

/// A zero-capacity channel endpoint pair in one shared cell.
///
/// Unlike a bounded queue, nothing is ever buffered for later at rest:
/// [`send`](SyncRendezvous::send) places its item in the single slot and
/// returns success only once a [`recv`](SyncRendezvous::recv) call has
/// taken that exact item out. If the send deadline passes first, the item
/// is retracted from the slot and returned to the sender, so a timed-out
/// send is never delivered later by surprise. If a receiver takes the item
/// at the deadline boundary, the send succeeds.
///
/// Senders are serialized through an internal lock: only one send is in
/// the handoff at a time and later senders wait for it to finish. A send's
/// timeout covers its own handoff wait once it becomes the active sender.
/// Receivers are not serialized; when several wait, any one of them may
/// take the next item.
pub struct SyncRendezvous<T> {
    slot: Mutex<Option<T>>,
    sender: Mutex<()>,
    placed: Condvar,
    taken: Condvar,
}

impl<T> Default for SyncRendezvous<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SyncRendezvous<T> {
    /// Creates an empty rendezvous with no sender or receiver waiting.
    #[must_use]
    pub fn new() -> Self {
        Self {
            slot: Mutex::new(None),
            sender: Mutex::new(()),
            placed: Condvar::new(),
            taken: Condvar::new(),
        }
    }

    /// Offers an item and waits until a receiver takes it or `timeout` passes.
    ///
    /// Delegates deadline tracking across spurious wakeups to
    /// [`Condvar::wait_timeout_while`]. On timeout the still-unclaimed item
    /// is retracted and returned; an item already taken at the boundary
    /// counts as a successful handoff.
    ///
    /// # Errors
    /// Returns the original item on timeout or if a mutex is poisoned.
    pub fn send(&self, item: T, timeout: Duration) -> Result<(), RendezvousError<T>> {
        let Ok(_active_sender) = self.sender.lock() else {
            return Err(RendezvousError::Poisoned(item));
        };
        let Ok(mut slot) = self.slot.lock() else {
            return Err(RendezvousError::Poisoned(item));
        };
        *slot = Some(item);
        self.placed.notify_one();
        match self
            .taken
            .wait_timeout_while(slot, timeout, |slot: &mut Option<T>| slot.is_some())
        {
            Ok((mut slot, _)) => match slot.take() {
                // Still in the slot: nobody arrived, so retract the item.
                Some(item) => Err(RendezvousError::TimedOut(item)),
                None => Ok(()),
            },
            Err(poisoned) => {
                let (mut slot, _) = poisoned.into_inner();
                match slot.take() {
                    Some(item) => Err(RendezvousError::Poisoned(item)),
                    None => Ok(()),
                }
            }
        }
    }

    /// Waits up to `timeout` for a sender's item and takes it.
    ///
    /// Taking the item is what releases the waiting sender. Delegates
    /// deadline tracking across spurious wakeups to
    /// [`Condvar::wait_timeout_while`].
    ///
    /// # Errors
    /// Returns [`RecvError::TimedOut`] if no item arrives in time, or
    /// [`RecvError::Poisoned`] if the mutex is poisoned.
    pub fn recv(&self, timeout: Duration) -> Result<T, RecvError> {
        let mut slot = self.slot.lock().map_err(|_| RecvError::Poisoned)?;
        if slot.is_none() && !timeout.is_zero() {
            let (next, _) = self
                .placed
                .wait_timeout_while(slot, timeout, |slot: &mut Option<T>| slot.is_none())
                .map_err(|_| RecvError::Poisoned)?;
            slot = next;
        }
        match slot.take() {
            Some(item) => {
                drop(slot);
                self.taken.notify_one();
                Ok(item)
            }
            None => Err(RecvError::TimedOut),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, mpsc};
    use std::thread;

    const GENEROUS: Duration = Duration::from_secs(5);

    #[test]
    fn paired_threads_exchange_an_item() {
        let rendezvous = Arc::new(SyncRendezvous::new());
        let sender = {
            let rendezvous = Arc::clone(&rendezvous);
            thread::spawn(move || {
                rendezvous
                    .send(String::from("payload"), GENEROUS)
                    .expect("receiver takes the item");
            })
        };
        let received = rendezvous.recv(GENEROUS).expect("sender places an item");
        assert_eq!(received, "payload");
        sender.join().expect("sender thread panicked");
    }

    #[test]
    fn sender_blocks_until_a_receiver_takes_the_item() {
        let rendezvous = Arc::new(SyncRendezvous::new());
        let (done_sender, done_receiver) = mpsc::channel::<()>();
        let sender = {
            let rendezvous = Arc::clone(&rendezvous);
            thread::spawn(move || {
                rendezvous.send(7_u32, GENEROUS).expect("handoff completes");
                done_sender.send(()).expect("test thread is listening");
            })
        };
        // A completed send is impossible before any recv, however the
        // threads are scheduled, so this can only fail on a broken handoff.
        assert!(matches!(
            done_receiver.recv_timeout(Duration::from_millis(100)),
            Err(mpsc::RecvTimeoutError::Timeout)
        ));
        assert_eq!(rendezvous.recv(GENEROUS), Ok(7));
        done_receiver
            .recv_timeout(GENEROUS)
            .expect("sender finishes after the take");
        sender.join().expect("sender thread panicked");
    }

    #[test]
    fn send_timeout_returns_the_item_and_retracts_it() {
        let rendezvous: SyncRendezvous<String> = SyncRendezvous::default();
        let rejected = rendezvous
            .send(String::from("unsent"), Duration::from_millis(20))
            .expect_err("no receiver ever arrives");
        assert!(matches!(rejected, RendezvousError::TimedOut(_)));
        assert_eq!(rejected.into_item(), "unsent");
        // The retracted item must not be delivered to a later receiver.
        assert_eq!(
            rendezvous.recv(Duration::from_millis(20)),
            Err(RecvError::TimedOut)
        );
    }

    #[test]
    fn recv_times_out_when_no_sender_arrives() {
        let rendezvous: SyncRendezvous<u32> = SyncRendezvous::new();
        assert_eq!(
            rendezvous.recv(Duration::from_millis(20)),
            Err(RecvError::TimedOut)
        );
        assert_eq!(rendezvous.recv(Duration::ZERO), Err(RecvError::TimedOut));
    }

    #[test]
    fn rendezvous_can_be_reused_for_sequential_handoffs() {
        let rendezvous = Arc::new(SyncRendezvous::new());
        let sender = {
            let rendezvous = Arc::clone(&rendezvous);
            thread::spawn(move || {
                for value in [1_u32, 2, 3] {
                    rendezvous.send(value, GENEROUS).expect("handoff completes");
                }
            })
        };
        let mut received = Vec::new();
        for _ in 0..3 {
            received.push(rendezvous.recv(GENEROUS).expect("sender places an item"));
        }
        assert_eq!(received, vec![1, 2, 3]);
        sender.join().expect("sender thread panicked");
    }

    #[test]
    fn zero_timeout_send_never_completes_without_a_waiting_take() {
        let rendezvous = SyncRendezvous::new();
        let rejected = rendezvous
            .send(9_u32, Duration::ZERO)
            .expect_err("no time to rendezvous");
        assert!(matches!(rejected, RendezvousError::TimedOut(9)));
        assert_eq!(rejected.into_item(), 9);
    }

    #[test]
    fn poisoned_rendezvous_returns_owned_item_and_typed_errors() {
        let rendezvous = Arc::new(SyncRendezvous::<String>::new());
        let poisoner = {
            let rendezvous = Arc::clone(&rendezvous);
            thread::spawn(move || {
                let _guard = rendezvous.slot.lock().expect("lock starts unpoisoned");
                panic!("simulated panic while holding lock");
            })
        };
        assert!(poisoner.join().is_err());
        let rejected = rendezvous
            .send(String::from("safe"), Duration::from_millis(20))
            .expect_err("poisoned lock rejects the send");
        assert!(matches!(rejected, RendezvousError::Poisoned(_)));
        assert_eq!(rejected.into_item(), "safe");
        assert_eq!(
            rendezvous.recv(Duration::from_millis(20)),
            Err(RecvError::Poisoned)
        );
    }
}
