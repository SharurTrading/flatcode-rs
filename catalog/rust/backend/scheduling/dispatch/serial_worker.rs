//! One dedicated thread with a bounded waiting queue and cancellable tickets.

use crate::coalescing_queue::CoalescingQueue;
use crate::fence_counter::{Fence, FenceCounter};
use std::{
    fmt, io,
    num::NonZeroUsize,
    sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError},
    thread::{self, JoinHandle},
};

/// Unaccepted work stays with the submitter.
pub enum WorkerRejection<T> {
    /// All waiting slots are occupied. Retry after a dequeue or cancellation.
    Full(T),
    /// The processor terminated unexpectedly.
    Stopped(T),
    /// This worker has no unused tickets left.
    Exhausted(T),
}

impl<T> WorkerRejection<T> {
    /// Recover the original item when every rejection has the same caller policy.
    #[must_use]
    pub fn into_item(self) -> T {
        match self {
            Self::Full(item) | Self::Stopped(item) | Self::Exhausted(item) => item,
        }
    }
}

impl<T> fmt::Display for WorkerRejection<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Full(_) => "worker queue is full",
            Self::Stopped(_) => "worker stopped",
            Self::Exhausted(_) => "worker tickets exhausted",
        })
    }
}

impl<T> fmt::Debug for WorkerRejection<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl<T> std::error::Error for WorkerRejection<T> {}

struct State<T> {
    queue: CoalescingQueue<Fence, T>,
    tickets: FenceCounter,
    closing: bool,
}

struct Inbox<T> {
    state: Mutex<State<T>>,
    ready: Condvar,
}

impl<T> Inbox<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        // Only queue bookkeeping runs under the lock. User code runs after dequeue.
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn next(&self) -> Option<T> {
        let mut state = self.lock();
        loop {
            if let Some((_, item)) = state.queue.pop() {
                return Some(item);
            }
            if state.closing {
                return None;
            }
            state = self
                .ready
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

struct Sender<T> {
    inbox: Arc<Inbox<T>>,
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        self.inbox.lock().closing = true;
        self.inbox.ready.notify_one();
    }
}

/// A serial processor for small queues. Capacity excludes the active item.
///
/// Dropping the handle requests a drain and detaches the thread. Use
/// [`shutdown`](Self::shutdown) to wait for completion and observe panics.
/// A panic in the processor stops the thread and can leave pending work unprocessed.
pub struct SerialWorker<T> {
    sender: Sender<T>,
    thread: JoinHandle<()>,
}

impl<T: Send + 'static> SerialWorker<T> {
    /// Starts one worker. The processor owns each item and reports its own results.
    ///
    /// # Errors
    /// Returns the OS error if the thread cannot be started.
    pub fn start(
        waiting: NonZeroUsize,
        mut process: impl FnMut(T) + Send + 'static,
    ) -> io::Result<Self> {
        let inbox = Arc::new(Inbox {
            state: Mutex::new(State {
                queue: CoalescingQueue::new(waiting),
                tickets: FenceCounter::default(),
                closing: false,
            }),
            ready: Condvar::new(),
        });
        let sender = Sender {
            inbox: Arc::clone(&inbox),
        };
        let thread = thread::Builder::new().spawn(move || {
            while let Some(item) = inbox.next() {
                process(item);
            }
        })?;
        Ok(Self { sender, thread })
    }

    /// Enqueues without waiting for the processor. Tickets belong to this worker only.
    ///
    /// # Errors
    /// Returns the item if the thread has finished, tickets ran out or the queue is full.
    pub fn try_submit(&self, item: T) -> Result<Fence, WorkerRejection<T>> {
        if self.thread.is_finished() {
            return Err(WorkerRejection::Stopped(item));
        }
        let inbox = &self.sender.inbox;
        let mut state = inbox.lock();
        let Some(ticket) = state.tickets.issue() else {
            return Err(WorkerRejection::Exhausted(item));
        };
        // A fresh key per submission prevents the queue from replacing earlier work.
        state
            .queue
            .submit(ticket, item)
            .map_err(|(_, item)| WorkerRejection::Full(item))?;
        drop(state);
        inbox.ready.notify_one();
        Ok(ticket)
    }

    /// Withdraws waiting work. Once dequeued, an item belongs to the processor.
    #[must_use]
    pub fn cancel(&self, ticket: Fence) -> Option<T> {
        self.sender.inbox.lock().queue.cancel(&ticket)
    }

    /// Closes admission and waits for remaining callbacks in FIFO order.
    ///
    /// # Errors
    /// Returns the panic payload if the processor panicked.
    ///
    /// # Panics
    /// May panic if called from the worker itself.
    pub fn shutdown(self) -> thread::Result<()> {
        drop(self.sender);
        self.thread.join()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    const TIMEOUT: Duration = Duration::from_secs(5);

    #[test]
    fn every_rejection_returns_the_owned_input() {
        struct PrintJob(String);

        for reject in [
            WorkerRejection::Full,
            WorkerRejection::Stopped,
            WorkerRejection::Exhausted,
        ] {
            let label = PrintJob(String::from("shipping label"));
            assert_eq!(reject(label).into_item().0, "shipping label");
        }
    }

    #[test]
    fn cancelling_waiting_work_frees_capacity_while_the_processor_is_busy() {
        let (started, running) = mpsc::channel();
        let (resume, gate) = mpsc::channel();
        let worker = SerialWorker::start(NonZeroUsize::MIN, move |job| {
            started.send(job).unwrap();
            if job == "cover" {
                gate.recv_timeout(TIMEOUT).unwrap();
            }
        })
        .unwrap();

        let active = worker.try_submit("cover").unwrap();
        assert_eq!(running.recv_timeout(TIMEOUT).unwrap(), "cover");
        assert_eq!(worker.cancel(active), None);
        let waiting = worker.try_submit("draft").unwrap();
        let Err(WorkerRejection::Full(retry)) = worker.try_submit("final") else {
            panic!("the only waiting slot is occupied");
        };
        assert_eq!(worker.cancel(waiting), Some("draft"));
        worker.try_submit(retry).unwrap();
        assert_eq!(worker.cancel(waiting), None);

        resume.send(()).unwrap();
        worker.shutdown().unwrap();
        assert_eq!(running.into_iter().collect::<Vec<_>>(), ["final"]);
    }

    #[test]
    fn shutdown_drains_duplicate_values_in_submission_order() {
        let (finished, order) = mpsc::channel();
        let worker = SerialWorker::start(NonZeroUsize::new(3).unwrap(), move |job| {
            finished.send(job).unwrap();
        })
        .unwrap();
        for job in ["print", "print", "bind"] {
            worker.try_submit(job).unwrap();
        }
        worker.shutdown().unwrap();
        assert_eq!(
            order.into_iter().collect::<Vec<_>>(),
            ["print", "print", "bind"]
        );
    }

    #[test]
    fn dropping_the_worker_closes_an_idle_thread() {
        let (notify, closed) = mpsc::channel::<()>();
        let worker =
            SerialWorker::start(NonZeroUsize::MIN, move |()| notify.send(()).unwrap()).unwrap();
        drop(worker);
        assert_eq!(
            closed.recv_timeout(TIMEOUT),
            Err(mpsc::RecvTimeoutError::Disconnected)
        );
    }

    #[test]
    fn shutdown_reports_a_panicking_processor() {
        let worker =
            SerialWorker::start(NonZeroUsize::MIN, |()| panic!("processor failed")).unwrap();
        worker.try_submit(()).unwrap();
        assert!(worker.shutdown().is_err());
    }

    #[test]
    fn ticket_exhaustion_returns_the_unsubmitted_item() {
        let worker = SerialWorker::start(NonZeroUsize::MIN, |_| {}).unwrap();
        worker.sender.inbox.lock().tickets = FenceCounter::after(u64::MAX);
        assert!(matches!(
            worker.try_submit("proof"),
            Err(WorkerRejection::Exhausted("proof"))
        ));
        worker.shutdown().unwrap();
    }
}
