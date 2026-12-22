modules! {
    "runtime.worker_group@0.1.0" => "worker_group.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::worker_group::WorkerGroup;),
        interface: "WorkerGroup::new(limit), has_capacity(), try_spawn(future: impl Future<Output = T> + Send + 'static), join_next().await, abort_and_join().await -> Vec<Result<T, JoinError>>",
        name: "Bounded structured task group",
        purpose: "Keep a fixed maximum of spawned unjoined tasks; recover rejected futures and observe task outcomes.",
        assumption: "Active Tokio runtime required for spawning; completed tasks occupy slots until joined. Dropping group aborts tasks.",
        example: "Limit concurrent background maintenance tasks and join each result.",
        requires: &[],
        aliases: &["bounded task group", "join set", "worker concurrency", "structured concurrency"],
    }
    "runtime.keyed_worker_group@0.1.0" => "keyed_worker_group.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::keyed_worker_group::KeyedWorkerGroup;),
        interface: "KeyedWorkerGroup::new(limit), try_spawn(key, future: impl Future<Output = T> + Send + 'static), join_next().await",
        name: "Keyed bounded worker group",
        purpose: "Deduplicate in-flight and completed-but-unjoined work by key and release the reservation when its task is joined, including failures.",
        assumption: "Active Tokio runtime required. Small equality-comparable keys; task slots are held until joined.",
        example: "Admit only one background refresh per resource identifier.",
        requires: &[],
        aliases: &["deduplicate jobs", "single flight tasks", "keyed worker pool", "unique job key"],
    }
    "runtime.worker_service@0.1.0" => "worker_service.rs" {
        architecture: true,
        completion: Asynchronous,
        async_inputs: &["runtime.request_client@0.1.0", "runtime.serve_request@0.1.0", "runtime.shutdown_signal@0.1.0"],
        binding: stringify!(use app_components::worker_service::worker_service;),
        interface: "worker_service(requests, shutdown, parallelism: NonZeroUsize, handler: Fn(T) -> F + Send + Sync + 'static).await -> Result<ServiceExit, JoinError> where F: Future<Output = R> + Send + 'static",
        name: "Supervised worker service",
        purpose: "Limit concurrent requests, match replies to their callers and report worker failures during shutdown.",
        assumption: "Active Tokio runtime and cancellation-safe Send operations. Keep shutdown trigger alive during drain. Accepted work runs even if reply is abandoned.",
        example: "Construct request_channel(MailboxCapacity::new(16)?), shutdown_signal(), then spawn worker_service with a nonzero parallelism and async handler.",
        requires: &["runtime.request_client@0.1.0", "runtime.request_reply@0.1.0", "runtime.serve_request@0.1.0", "runtime.shutdown_signal@0.1.0", "runtime.mailbox_capacity@0.1.0"],
        aliases: &["async worker service", "supervised worker pool", "bounded task service", "graceful shutdown queue", "background request processing"],
    }
    "runtime.supervised_pool@0.1.0" => "supervised_pool.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.bounded_spawn_gate@0.1.0", "runtime.owned_task@0.1.0"],
        binding: stringify!(use app_components::supervised_pool::SupervisedPool;),
        interface: "SupervisedPool::new(max_concurrent), submit(future).await, join_all().await, abort_all().await, active_count()",
        name: "Supervised task pool",
        purpose: "Spawn owned tasks through a concurrency gate and join or abort them as one pool.",
        assumption: "Tokio runtime. Collect retained results with join_all or abort_all. Cancelling a join preserves uncollected outcomes.",
        example: "Run a bounded set of background jobs with one shutdown path.",
        requires: &["runtime.bounded_spawn_gate@0.1.0", "runtime.owned_task@0.1.0"],
        aliases: &["supervised pool", "task pool", "bounded worker pool"],
    }
}
