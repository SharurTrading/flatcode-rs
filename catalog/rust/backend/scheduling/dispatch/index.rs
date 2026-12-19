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
}
