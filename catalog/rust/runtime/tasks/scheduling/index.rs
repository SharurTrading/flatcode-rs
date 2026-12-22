modules! {
    "runtime.bounded_blocking@0.1.0" => "bounded_blocking.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::bounded_blocking::BlockingPool;),
        interface: "BlockingPool::new(capacity), run(operation).await -> Result<T, BlockingError>, close()",
        name: "Bounded blocking task pool",
        purpose: "Limit admitted blocking work, holding capacity inside the closure even if the asynchronous caller is cancelled.",
        assumption: "Active Tokio runtime. Running blocking operations cannot be forcibly stopped. Closing the pool rejects pending admissions.",
        example: "Run expensive synchronous parsing off the UI executor without unbounded parallelism.",
        requires: &["runtime.mailbox_capacity@0.1.0"],
        aliases: &["spawn blocking limiter", "cpu work pool", "bounded blocking operations", "blocking task backpressure"],
    }
    "runtime.ordered_parallel_map@0.1.0" => "ordered_parallel_map.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::ordered_parallel_map::ordered_parallel_map;),
        interface: "ordered_parallel_map(inputs, parallelism, map: FnMut(I::Item) -> F).await -> Result<Vec<T>, ParallelMapError<E>> where F: Future<Output = Result<T, E>> + Send + 'static",
        name: "Bounded input-order parallel map",
        purpose: "Run a finite input iterator with bounded concurrent tasks, preserving input-order output and aborting active work on first observed failure.",
        assumption: "Active Tokio runtime; input finite and future cancellation-safe. Results are collected in memory.",
        example: "Fetch independent items concurrently while retaining request order.",
        requires: &[],
        aliases: &["parallel map", "bounded concurrent mapping", "ordered task results", "limited parallel jobs"],
    }
    "runtime.retry_async@0.1.0" => "retry_async.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::retry_async::retry_async;),
        interface: "retry_async(operation: FnMut() -> F, can_retry, delays: IntoIterator<Item = D>).await -> Result<T, E> where F: Future<Output = Result<T, E>>, D: Future<Output = ()>",
        name: "Scheduled asynchronous retry",
        purpose: "Retry only errors classified as transient, consuming exactly one delay future per retry and returning the last failed attempt on exhaustion.",
        assumption: "Use a finite delay schedule for a finite bound. Operation must tolerate repetition and cancellation; caller owns retry policy.",
        example: "Retry an async fetch using delay futures from a capped backoff schedule.",
        requires: &[],
        aliases: &["async retry", "retry with delay", "retry transient errors", "retry scheduler"],
    }
    "runtime.periodic_worker@0.1.0" => "periodic_worker.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.shutdown_signal@0.1.0"],
        binding: stringify!(use app_components::periodic_worker::periodic_worker;),
        interface: "periodic_worker(interval, shutdown, operation: FnMut() -> F).await -> Result<ShutdownMode, E> where F: Future<Output = Result<(), E>>",
        name: "Serial periodic worker with shutdown",
        purpose: "Execute a serial periodic operation with missed ticks skipped, finishing active work on drain or cancelling it on abort.",
        assumption: "Tokio time runtime; caller supplies interval. Operations must tolerate cancellation. First tick follows the supplied interval.",
        example: "Refresh a cache periodically without overlapping operations or catch-up bursts.",
        requires: &["runtime.shutdown_signal@0.1.0"],
        aliases: &["periodic async job", "interval worker", "scheduled refresh", "skip missed ticks"],
    }
    "runtime.timeout_task@0.1.0" => "timeout_task.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.owned_task@0.1.0"],
        binding: stringify!(use app_components::timeout_task::with_timeout;),
        interface: "with_timeout(task, deadline).await -> TimeoutOutcome<T>",
        name: "Deadline-bounded owned task",
        purpose: "Join an owned task or abort it at a caller deadline so nothing outlives the call.",
        assumption: "Tokio runtime. A timed-out task is aborted and its join outcome observed before returning.",
        example: "Cap a background computation at the request deadline.",
        requires: &["runtime.owned_task@0.1.0"],
        aliases: &["task timeout", "abort after deadline", "deadline-bounded join"],
    }
    "runtime.bounded_spawn_gate@0.1.0" => "bounded_spawn_gate.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.owned_task@0.1.0"],
        binding: stringify!(use app_components::bounded_spawn_gate::BoundedSpawnGate;),
        interface: "BoundedSpawnGate::new(max_concurrent), spawn(future).await -> OwnedTask<T>, try_spawn(future) -> Option<OwnedTask<T>>",
        name: "Bounded task spawn gate",
        purpose: "Spawn owned tasks only while a concurrency permit is available, held for the task's whole life.",
        assumption: "Tokio runtime. The permit frees when the task future is dropped, including after abort and join.",
        example: "Cap how many background jobs run at once.",
        requires: &["runtime.owned_task@0.1.0"],
        aliases: &["bounded spawn", "spawn gate", "task concurrency cap"],
    }
    "runtime.pool_scaler@0.1.0" => "pool_scaler.rs" {
        binding: stringify!(use app_components::pool_scaler::PoolScaler;),
        interface: "PoolScaler::new(min_workers, max_workers, per_worker_queue_capacity, calm_ticks_to_shrink), observe(queue_depth, now) -> ScaleDecision",
        name: "Worker pool scaler",
        purpose: "Scale workers up immediately with queue depth and down only after a calm period.",
        assumption: "A depth spike during the calm window restarts the shrink delay.",
        example: "Size a worker pool from its queue without flapping.",
        requires: &[],
        aliases: &["pool scaler", "worker autoscaling", "queue depth scaling"],
    }
}
