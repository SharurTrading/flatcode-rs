modules! {
    "runtime.mailbox_capacity@0.1.0" => "mailbox_capacity.rs" {
        binding: stringify!(use app_components::mailbox_capacity::MailboxCapacity;),
        interface: "MailboxCapacity::new(capacity: usize) -> Result<MailboxCapacity, InvalidCapacity>",
        name: "Bounded Tokio mailbox capacity",
        purpose: "Reject channel capacities outside Tokio's supported positive range.",
        assumption: "Tokio sync feature; capacity counts buffered elements.",
        example: "Validate configuration before creating a request queue.",
        requires: &[],
        aliases: &["validate queue capacity", "channel capacity limit", "positive bounded mailbox"],
    }
    "runtime.request_reply@0.1.0" => "request_reply.rs" {
        binding: stringify!(use app_components::request_reply::request_reply;),
        interface: "request_reply(input) -> (Request<T, R>, oneshot::Receiver<R>)",
        name: "Correlated request and reply envelope",
        purpose: "Bind one owned request to its unique reply route; recover unprocessed input or detect abandonment.",
        assumption: "Tokio sync feature. The worker owns the request; the caller owns the response receiver.",
        example: "Send the envelope to a worker and await the returned response receiver.",
        requires: &[],
        aliases: &["oneshot reply", "request envelope", "correlated response channel"],
    }
    "runtime.request_client@0.1.0" => "request_client.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::request_client::request_channel;),
        interface: "request_channel(capacity) -> (RequestClient<T, R>, mpsc::Receiver<Request<T, R>>); client.try_submit(input), client.submit(input).await, client.reserve().await",
        name: "Bounded asynchronous request client",
        purpose: "Admit requests with queue backpressure and return a correlated response receiver; rejected input is recoverable.",
        assumption: "Tokio sync feature and async executor for waiting. Cancelling submit before admission drops the input. Submission success means queued, not executed.",
        example: "try_submit a command from a UI and await its reply outside the UI thread.",
        requires: &["runtime.mailbox_capacity@0.1.0", "runtime.request_reply@0.1.0"],
        aliases: &["bounded request reply", "async command client", "mailbox backpressure", "queue requests", "request admission"],
    }
    "runtime.serve_request@0.1.0" => "serve_request.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::serve_request::serve_request;),
        interface: "serve_request(request, operation: FnOnce(T) -> F).await -> Delivery where F: Future<Output = R>",
        name: "Finish accepted request and report reply delivery",
        purpose: "Run an admitted operation to completion, even if the reply recipient leaves; distinguish delivered from abandoned responses.",
        assumption: "Tokio async executor. Dropping the service future cancels the operation; caller departure alone does not cancel it.",
        example: "Process an admitted write operation even when its caller stops waiting.",
        requires: &["runtime.request_reply@0.1.0"],
        aliases: &["request handler", "send response", "finish accepted request", "abandoned response"],
    }
    "runtime.cancel_abandoned@0.1.0" => "cancel_abandoned.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.serve_request@0.1.0"],
        binding: stringify!(use app_components::cancel_abandoned::cancel_abandoned;),
        interface: "cancel_abandoned(request, operation: FnOnce(T) -> F).await -> Delivery where F: Future<Output = R>",
        name: "Cancel abandoned request work",
        purpose: "Skip previously abandoned requests and cancel disposable in-flight work when its reply route closes.",
        assumption: "Tokio async executor; operation must tolerate cancellation and effects already made remain. Abandonment wins a simultaneous race.",
        example: "Stop calculating a preview when its caller drops the response receiver.",
        requires: &["runtime.request_reply@0.1.0", "runtime.serve_request@0.1.0"],
        aliases: &["cancel on caller disconnect", "cancel abandoned request", "request cancellation"],
    }
    "runtime.receive_batch@0.1.0" => "receive_batch.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::receive_batch::receive_batch;),
        interface: "receive_batch(&mut receiver, limit: NonZeroUsize, deadline: impl Future<Output = ()>).await -> Batch<T>",
        name: "Bounded deadline-based batch receive",
        purpose: "Preserve message order while collecting until a count limit, deadline signal or closed and drained input.",
        assumption: "Tokio async executor. Deadline supplied by caller; dropping a partially accumulated future discards its entries.",
        example: "Collect up to 100 queued events or until a 50 ms timer expires.",
        requires: &[],
        aliases: &["batch async queue", "time or size batch", "deadline batching", "collect queued messages"],
    }
    "runtime.bounded_fanout@0.1.0" => "bounded_fanout.rs" {
        binding: stringify!(use app_components::bounded_fanout::BoundedFanout;),
        interface: "BoundedFanout::new(capacity), subscribe() -> mpsc::Receiver<Arc<T>>, publish(&Arc<T>) -> FanoutReport",
        name: "Bounded nonblocking event fanout",
        purpose: "Deliver immutable event snapshots into independent bounded queues with explicit full and disconnected subscriber counts.",
        assumption: "Tokio sync feature. Slow subscribers miss new events while keeping queued ones; new subscriptions have no replay.",
        example: "Fan out status notifications to independently paced subscribers.",
        requires: &["runtime.mailbox_capacity@0.1.0"],
        aliases: &["event bus", "bounded publish subscribe", "broadcast with backpressure", "slow subscriber handling"],
    }
    "runtime.request_with_deadline@0.1.0" => "request_with_deadline.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.request_client@0.1.0"],
        binding: stringify!(use app_components::request_with_deadline::request_with_deadline;),
        interface: "request_with_deadline(&client, input, deadline: impl Future<Output = ()>).await -> Result<R, CallError<T>>",
        name: "One deadline for request admission and reply",
        purpose: "Use one deadline for waiting on bounded admission and the response; distinguish pre-admission from post-admission timeout.",
        assumption: "Tokio async executor; ready deadline wins. After admission timeout or cancellation leaves operation outcome uncertain.",
        example: "Bound a complete service call with one deadline.",
        requires: &["runtime.request_client@0.1.0", "runtime.request_reply@0.1.0", "runtime.mailbox_capacity@0.1.0"],
        aliases: &["request deadline", "request timeout", "queue and response timeout", "deadline for command", "total time limit", "sending and receiving timeout"],
    }
    "runtime.deadline_budget@0.1.0" => "deadline_budget.rs" {
        binding: stringify!(use app_components::deadline_budget::DeadlineBudget;),
        interface: "DeadlineBudget::new(start_tick, budget_ticks), remaining_ticks(now), is_expired(now), child_budget(now_tick, reserve_ticks) -> Option<DeadlineBudget>",
        name: "Propagated deadline budget",
        purpose: "Track remaining time to one deadline and carve child budgets that keep a caller reserve.",
        assumption: "Parent and children share a nondecreasing tick clock. The budget expires exactly at its deadline tick.",
        example: "Give a downstream call whatever request time remains minus a serialization reserve.",
        requires: &[],
        aliases: &["deadline budget", "remaining time", "child deadline", "time-to-live budget"],
    }
    "runtime.inflight_dedup@0.1.0" => "inflight_dedup.rs" {
        binding: stringify!(use app_components::inflight_dedup::InflightDedup;),
        interface: "InflightDedup::new(), begin(key) -> DedupRole, finish(&key) -> Option<usize>, waiter_count(&key)",
        name: "In-flight request deduplication state",
        purpose: "Elect one leader per in-flight key and count followers waiting on its outcome.",
        assumption: "Pure state only; the caller runs the leader's work, shares the outcome, then finishes the key.",
        example: "Collapse concurrent identical report requests into one computation.",
        requires: &[],
        aliases: &["inflight dedup", "request coalescing", "singleflight state"],
    }
    "runtime.cancellation_registry@0.1.0" => "cancellation_registry.rs" {
        binding: stringify!(use app_components::cancellation_registry::CancellationRegistry;),
        interface: "CancellationRegistry::register(request_id) -> CancelToken, cancel(request_id), is_cancelled(&token), finish(&token)",
        name: "Generation-checked cancellation registry",
        purpose: "Cancel registered requests by id while stale tokens from earlier registrations stay harmless.",
        assumption: "Generations distinguish registrations only while an id stays registered; re-registering clears its cancelled flag.",
        example: "Cancel a long search when its client disconnects.",
        requires: &[],
        aliases: &["cancellation registry", "cancel tokens", "request cancellation"],
    }
    "runtime.send_before_deadline@0.1.0" => "send_before_deadline.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::send_before_deadline::send_before_deadline;),
        interface: "send_before_deadline(&sender, item, deadline).await -> Result<(), SendBeforeDeadlineError<T>>",
        name: "Send before deadline",
        purpose: "Send on a bounded channel before a deadline, always returning the item on timeout or close.",
        assumption: "Tokio mpsc. Capacity is reserved first, so a successful reserve makes the send itself infallible.",
        example: "Enqueue a job only if space frees up before the client deadline.",
        requires: &[],
        aliases: &["send with timeout", "deadline send", "timed enqueue"],
    }
    "runtime.async_token_bucket@0.1.0" => "async_token_bucket.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::async_token_bucket::AsyncTokenBucket;),
        interface: "AsyncTokenBucket::new(capacity, refill_tokens, refill_interval), acquire(tokens).await, try_acquire(tokens), available()",
        name: "Async token bucket",
        purpose: "Wait asynchronously for token-bucket capacity with timed refills.",
        assumption: "Tokio runtime. Fairness between waiting acquirers follows mutex order only.",
        example: "Pace outbound async calls without blocking threads.",
        requires: &[],
        aliases: &["async token bucket", "async rate limiter", "await tokens"],
    }
    "runtime.retrying_client@0.1.0" => "retrying_client.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.retry_async@0.1.0"],
        binding: stringify!(use app_components::retrying_client::send_with_retry;),
        interface: "send_with_retry(send, delays).await -> Result<T, E>, send_with_retry_counted(send, delays).await -> (Result<T, E>, usize)",
        name: "Retrying request send",
        purpose: "Retry every failed send while delay futures remain, optionally counting attempts.",
        assumption: "Every error is retryable; classify errors with retry_async directly when that is wrong. Sends must tolerate repetition.",
        example: "Resend an idempotent request until upstream accepts it.",
        requires: &["runtime.retry_async@0.1.0"],
        aliases: &["retrying client", "send with retry", "counted retries"],
    }
    "runtime.async_bulkhead@0.1.0" => "async_bulkhead.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::async_bulkhead::AsyncBulkheads;),
        interface: "AsyncBulkheads::new(), register(key, limit), acquire(&key).await, try_acquire(&key), available(&key)",
        name: "Async per-key bulkheads",
        purpose: "Cap concurrent async work independently per partition with owned semaphore permits.",
        assumption: "Tokio runtime. Permits free on drop, including after task cancellation drops the future.",
        example: "Isolate a slow tenant from the rest of an async service.",
        requires: &[],
        aliases: &["async bulkhead", "per-key semaphore", "async partition limit"],
    }
}
