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
}
