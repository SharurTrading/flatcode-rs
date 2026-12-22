modules! {
    "backend.sync_latest_value@0.1.0" => "sync_latest_value.rs" {
        binding: stringify!(use app_components::sync_latest_value::SyncLatestValue;),
        interface: "SyncLatestValue<T>::new(), publish(value)->Result<Option<T>,PublishError<T>>, take()->Result<Option<T>,TakeError>, close()->Result<(),TakeError>",
        name: "Sync latest value",
        purpose: "Exchange only the latest owned value through a synchronized single-slot mailbox.",
        assumption: "Publishing replaces a previously unread value and returns the replaced value; close prevents new publication but a retained value remains readable; poison is reported.",
        example: "SyncLatestValue::new()",
        requires: &[],
        aliases: &["sync latest value"],
    }
    "backend.sync_bounded_queue@0.1.0" => "sync_bounded_queue.rs" {
        binding: stringify!(use app_components::sync_bounded_queue::SyncBoundedQueue;),
        interface: "SyncBoundedQueue<T>::new(capacity)->Result<Self,ZeroCapacity>, try_push(item), push(item), push_timeout(item,timeout), try_pop(), pop(), close(), abort()->Result<Vec<T>,QueuePoisoned>, len(), is_empty(), is_closed()",
        name: "Sync bounded FIFO queue",
        purpose: "Share a bounded FIFO queue across threads with recoverable rejections, graceful close, abort draining, and timed admission.",
        assumption: "Positive capacity. Timeout covers waiting for space after locking. Close allows FIFO draining. Abort returns queued items. Poison preserves rejected items.",
        example: "SyncBoundedQueue::new(capacity)",
        requires: &["backend.bounded_queue@0.1.0"],
        aliases: &[
            "blocking bounded queue",
            "condvar queue",
            "sync channel timeout",
            "cancellable bounded queue",
            "multi producer consumer queue",
        ],
    }
    "backend.sync_shutdown_signal@0.1.0" => "sync_shutdown_signal.rs" {
        binding: stringify!(use app_components::sync_shutdown_signal::sync_shutdown_signal;),
        interface: "sync_shutdown_signal()->(SyncShutdownTrigger,SyncShutdownListener), drain(), abort(), mode(), wait_for_shutdown(), wait_for_abort(), wait_for_shutdown_timeout(timeout)",
        name: "Sync shutdown signal",
        purpose: "Broadcast monotonic Running -> Drain -> Abort transitions across synchronous threads without Tokio, escalating to abort when all triggers drop.",
        assumption: "Synchronous Condvar counterpart to runtime.shutdown_signal@0.1.0. Dropping the last trigger signals Abort. Listeners treat poison as Abort.",
        example: "let (trigger, listener) = sync_shutdown_signal();",
        requires: &[],
        aliases: &[
            "sync shutdown",
            "blocking cancellation",
            "thread shutdown signal",
            "graceful drain signal",
        ],
    }
    "backend.sync_once_init@0.1.0" => "sync_once_init.rs" {
        binding: stringify!(use app_components::sync_once_init::SyncOnceInit;),
        interface: "SyncOnceInit<T>::new(), get()->Result<Option<Arc<T>>,InitPoisoned>, get_or_try_init(init)->Result<Arc<T>,InitError<E>>",
        name: "Sync fallible once initializer",
        purpose: "Initialize a shared value lazily across threads with singleflight waiting, retry after error, and unwind-safe reset on panic.",
        assumption: "Stable alternative to OnceLock::get_or_try_init without unsafe code. Do not call get_or_try_init reentrantly from inside init.",
        example: "cell.get_or_try_init(|| open_resource())",
        requires: &[],
        aliases: &[
            "once lock try init",
            "fallible lazy init",
            "singleflight init",
            "retryable once cell",
        ],
    }
    "backend.sync_semaphore@0.1.0" => "sync_semaphore.rs" {
        binding: stringify!(use app_components::sync_semaphore::SyncSemaphore;),
        interface: "SyncSemaphore::new(limit), try_acquire(units), acquire(units), acquire_timeout(units,timeout), close(), available(), limit(), is_closed()",
        name: "Sync weighted FIFO semaphore",
        purpose: "Bound concurrent weighted capacity across synchronous threads with FIFO fairness, close wakeup, and scoped RAII permits.",
        assumption: "Zero-dependency std::sync semaphore. Requests above limit fail immediately; waiters are served strictly in arrival order; forgetting a permit holds capacity.",
        example: "let _permit = semaphore.acquire(units)?;",
        requires: &[],
        aliases: &[
            "sync semaphore",
            "counting semaphore",
            "weighted permit",
            "fair thread semaphore",
        ],
    }
    "backend.sync_broadcast@0.1.0" => "sync_broadcast.rs" {
        binding: stringify!(use app_components::sync_broadcast::SyncBroadcast;),
        interface: "SyncBroadcast::new(capacity), publish(value) -> u64, subscribe() -> BroadcastReceiver<T>, recv_timeout(timeout)",
        name: "Thread broadcast with lag detection",
        purpose: "Publish cloned values to many receivers with bounded retained history and explicit lag reports.",
        assumption: "Receivers see only values published after subscribing. A lagging receiver learns how many values it missed.",
        example: "Fan configuration changes out to worker threads.",
        requires: &[],
        aliases: &["sync broadcast", "thread broadcast", "broadcast channel"],
    }
    "backend.sync_rendezvous@0.1.0" => "sync_rendezvous.rs" {
        binding: stringify!(use app_components::sync_rendezvous::SyncRendezvous;),
        interface: "SyncRendezvous::new(), send(item, timeout), recv(timeout)",
        name: "Thread rendezvous handoff",
        purpose: "Hand one item directly from a sending thread to a receiving thread with no buffering.",
        assumption: "One sender at a time. Timeouts return the unhanded item to the sender.",
        example: "Pass work between two threads that must stay in lockstep.",
        requires: &[],
        aliases: &["rendezvous channel", "zero capacity handoff", "sync exchange"],
    }
    "backend.sync_generation_cell@0.1.0" => "sync_generation_cell.rs" {
        binding: stringify!(use app_components::sync_generation_cell::SyncGenerationCell;),
        interface: "SyncGenerationCell::new(), begin() -> u64, current() -> u64, is_current(token) -> bool",
        name: "Atomic generation cell",
        purpose: "Issue and check generation tokens from many threads with one atomic counter.",
        assumption: "The counter saturates instead of wrapping. Tokens compare by equality only.",
        example: "Let worker threads drop results from superseded requests.",
        requires: &[],
        aliases: &["atomic generation", "thread-safe epoch", "generation cell"],
    }
    "backend.sync_watch@0.1.0" => "sync_watch.rs" {
        binding: stringify!(use app_components::sync_watch::SyncWatch;),
        interface: "SyncWatch::new(initial), send(value), get(), version(), wait_for_version(after, timeout)",
        name: "Sync watch cell",
        purpose: "Share the latest cloned value across threads and block waiters until a newer version lands.",
        assumption: "Only the latest value is kept; slow waiters skip versions. Lock poisoning is reported.",
        example: "Publish configuration updates worker threads wait on.",
        requires: &[],
        aliases: &["sync watch", "watch channel", "latest value notify"],
    }
}
