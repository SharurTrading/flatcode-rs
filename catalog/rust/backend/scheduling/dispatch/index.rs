modules! {
    "backend.job_board@0.1.0" => "job_board.rs" {
        architecture: true,
        binding: stringify!(use app_components::job_board::JobBoard;),
        interface: "JobBoard<K,T,P,R,E>::start(waiting: NonZeroUsize, process) · submit(key, input), status(&key), cancel(&key), iter(), forget(&key), shutdown()",
        name: "Keyed background job queue",
        purpose: "Track FIFO jobs by key, reject duplicates and keep outcomes until dismissed.",
        assumption: "Ordered keys. Waiting limit excludes active. In-memory history grows until forget. Snapshots are per job. Join waits for callbacks.",
        example: "board.submit(id, task).map_err(|e| e.into_parts())",
        requires: &["backend.tracked_worker@0.1.0"],
        aliases: &["job history", "keyed job tracking", "track jobs by id", "deduplicate background jobs"],
    }
    "backend.serial_worker@0.1.0" => "serial_worker.rs" {
        architecture: true,
        binding: stringify!(use app_components::serial_worker::SerialWorker;),
        interface: "SerialWorker::start(waiting: NonZeroUsize, process: FnMut(T)) -> io::Result<Self>, try_submit(item) -> Result<Fence, WorkerRejection<T>>, cancel(ticket) -> Option<T>, shutdown(self) -> thread::Result<()>",
        name: "Single background worker with a bounded FIFO job queue",
        purpose: "Queue work in memory on one dedicated thread. Cancel waiting work by ticket and drain on shutdown.",
        assumption: "Small in-memory queue. Tasks must return for shutdown to finish. Tickets are local to one worker. Caller owns persistence, results and task errors.",
        example: "Keep the ticket to withdraw a waiting export. Recover rejected input with error.into_item().",
        requires: &["backend.coalescing_queue@0.1.0", "backend.fence_counter@0.1.0"],
        aliases: &["serial executor", "worker thread", "queued job cancellation", "cancellable background work"],
    }
    "backend.tracked_worker@0.1.0" => "tracked_worker.rs" {
        architecture: true,
        binding: stringify!(use app_components::tracked_worker::TrackedWorker;),
        interface: "TrackedWorker<T,P,R,E>::start(waiting: NonZeroUsize, process: FnMut(T, &dyn Fn(P)) -> Result<R,E>) -> io::Result<Self>, try_submit(T) -> Result<WorkHandle<P,R,E>, WorkerRejection<T>>, cancel(&handle) -> Option<T>, shutdown(self) -> thread::Result<()>",
        name: "Background queue with progress and per-job results",
        purpose: "Run one job at a time. Keep a handle to read live status, cancel waiting work and observe failure or completion.",
        assumption: "In memory. Latest value per handle, no atomic view across jobs. Caller owns IDs, progress units and persistence. Shutdown waits for callbacks.",
        example: "Recover rejected input with error.into_item(). Map handle.status().as_ref() once for live and final views. WorkStatus variants: Queued, Running(Option<P>), Succeeded(R), Failed(E), Cancelled, Interrupted.",
        requires: &["backend.serial_worker@0.1.0", "backend.fence_counter@0.1.0"],
        aliases: &["tracked worker", "job status", "background task progress", "monitor queued jobs", "worker lifecycle", "cancellable queued jobs"],
    }
    "backend.fair_dispatch@0.1.0" => "fair_dispatch.rs" {
        binding: stringify!(use app_components::fair_dispatch::FairDispatch;),
        interface: "FairDispatch::new(backlog, per_key, parallelism), enqueue(key, value), dispatch(), complete(&key, fence), is_idle()",
        name: "Fair bounded dispatch with key exclusivity",
        purpose: "Schedule round-robin keyed work while capping active keys and reject stale completion generations.",
        assumption: "Single owner; positive queue and active bounds. Worker completes exactly its issued key/fence or caller handles lost work separately.",
        example: "Run multiple jobs concurrently while serializing each resource's updates.",
        requires: &["backend.fair_queue@0.1.0", "backend.fence_counter@0.1.0"],
        aliases: &["fair worker scheduler", "per key concurrent limit", "key exclusive dispatch", "keyed parallel work scheduler"],
    }
    "backend.partition_rebalance@0.1.0" => "partition_rebalance.rs" {
        binding: stringify!(use app_components::partition_rebalance::partition_rebalance;),
        interface: "partition_rebalance(current: &[Option<K>], workers: &[K]) -> Result<Vec<K>, RebalanceError>",
        name: "Balanced partition reassignment",
        purpose: "Balance partition counts across unique available workers while minimizing ownership changes and resolving ties deterministically.",
        assumption: "All partitions have equal weight; previous owners may be missing or unavailable. Ordered cloneable worker identifiers.",
        example: "Redistribute queue partitions after a worker joins or leaves.",
        requires: &[],
        aliases: &["rebalance partitions", "partition assignment", "balanced worker assignment", "minimize movement"],
    }
    "backend.least_connections@0.1.0" => "least_connections.rs" {
        binding: stringify!(use app_components::least_connections::LeastConnections;),
        interface: "LeastConnections::register(key), pick() -> Option<&K>, begin(&key) -> Option<ConnectionPermit<K>>, end(permit) -> Result<(), ConnectionPermit<K>>, pick_and_begin()",
        name: "Least-connections balancer",
        purpose: "Track active counts per backend and pick the least busy, breaking ties by registration order.",
        assumption: "A dropped permit without end leaks its count. End accepts only permits issued by this selector and returns foreign permits unchanged. Picks do not reserve; begin does.",
        example: "Spread connections over equally capable backends.",
        requires: &[],
        aliases: &["least connections", "connection balancing", "least busy backend"],
    }
    "backend.affinity_dispatcher@0.1.0" => "affinity_dispatcher.rs" {
        binding: stringify!(use app_components::affinity_dispatcher::AffinityDispatcher;),
        interface: "AffinityDispatcher::new(shard_hashes, queue_capacity), dispatch(key_hash, item) -> Result<usize, QueueFull<T>>, take(shard)",
        name: "Key-affinity sharded queues",
        purpose: "Route items to one bounded queue per shard by rendezvous hashing on the key.",
        assumption: "Same key hash always lands on the same shard while shard hashes are unchanged.",
        example: "Keep per-key ordering by pinning keys to shard queues.",
        requires: &["backend.shard_router@0.1.0", "backend.bounded_queue@0.1.0"],
        aliases: &["affinity dispatch", "sharded queues", "keyed queues"],
    }
    "backend.fair_shard_dispatcher@0.1.0" => "fair_shard_dispatcher.rs" {
        binding: stringify!(use app_components::fair_shard_dispatcher::FairShardDispatcher;),
        interface: "FairShardDispatcher::new(shard_hashes, queue_capacity), dispatch(key_hash, item), take_next() -> Option<(usize, T)>",
        name: "Fair sharded dispatcher",
        purpose: "Drain key-affinity shard queues round-robin so no shard starves.",
        assumption: "Dispatch affinity follows the underlying rendezvous routing.",
        example: "Serve sharded queues fairly from one worker.",
        requires: &["backend.affinity_dispatcher@0.1.0"],
        aliases: &["fair shard dispatch", "round robin shards", "shard fairness"],
    }
    "backend.work_stealing_scheduler@0.1.0" => "work_stealing_scheduler.rs" {
        binding: stringify!(use app_components::work_stealing_scheduler::WorkStealingScheduler;),
        interface: "WorkStealingScheduler::new(workers), submit(worker, item), pop_or_steal(worker), total_len()",
        name: "Work-stealing scheduler",
        purpose: "Give each worker its own deque and let idle workers steal oldest work from neighbours.",
        assumption: "Workers are fixed and index-addressed. Every item is taken exactly once.",
        example: "Balance a thread pool with uneven follow-up work.",
        requires: &["backend.work_deque@0.1.0"],
        aliases: &["work stealing scheduler", "stealing pool", "per-worker deques"],
    }
}
