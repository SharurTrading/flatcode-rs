modules! {
    "runtime.revision_mailbox@0.1.0" => "revision_mailbox.rs" {
        binding: stringify!(use app_components::revision_mailbox::revision_mailbox;),
        interface: "revision_mailbox() -> (RevisionPublisher<T>, RevisionReceiver<T>); publisher.submit(input), publisher.current()",
        name: "Revisioned latest-input mailbox",
        purpose: "Coalesce pending submissions into one immutable, monotonically numbered snapshot; return rejected inputs without wrapping revisions.",
        assumption: "Tokio sync feature. One producer. Release watch guards before sending or awaiting. A consumer may disconnect after admission.",
        example: "Submit a search query and keep its returned revision to identify current results.",
        requires: &[],
        aliases: &["latest input", "watch mailbox", "coalesce input updates", "revisioned query", "latest wins mailbox"],
    }
    "runtime.revision_status@0.1.0" => "revision_status.rs" {
        binding: stringify!(use app_components::revision_status::RevisionStatus;),
        interface: "RevisionStatus<T>::current(expected: Option<u64>) -> CurrentStatus<'_, T>",
        name: "Current-revision background status",
        purpose: "Project background states against a caller's submission revision and suppress obsolete results and cancellations.",
        assumption: "Use revision numbers from the same mailbox. A stale state is pending for a newer revision.",
        example: "Render only search results with the current submitted query revision.",
        requires: &["runtime.revision_mailbox@0.1.0"],
        aliases: &["stale result suppression", "revision match", "background loading error state", "ignore stale search results"],
    }
    "runtime.latest_pipeline@0.1.0" => "latest_pipeline.rs" {
        architecture: true,
        completion: Asynchronous,
        async_inputs: &["runtime.shutdown_signal@0.1.0"],
        binding: stringify!(use app_components::latest_pipeline::latest_pipeline;),
        interface: "latest_pipeline(input: RevisionReceiver<T>, output: watch::Sender<RevisionStatus<R>>, shutdown, process: FnMut(Arc<Revision<T>>) -> F).await -> PipelineExit where F: Future<Output = R>",
        name: "Background pipeline for the latest request",
        purpose: "Cancel superseded work and tag results by revision so the UI can ignore stale updates.",
        assumption: "Tokio async executor. Use cancellation-safe futures and gate presentation with RevisionStatus::current. Release watch guards before sending or awaiting. Drain and abort both interrupt disposable work.",
        example: "Create revision_mailbox, watch::channel(RevisionStatus::Idle) and shutdown_signal; submit UI queries and render only current output.",
        requires: &["runtime.revision_mailbox@0.1.0", "runtime.revision_status@0.1.0", "runtime.shutdown_signal@0.1.0"],
        aliases: &["latest wins worker", "background search pipeline", "cancel stale query", "async UI search", "cancellable background processing"],
    }
    "runtime.debounce_latest@0.1.0" => "debounce_latest.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::debounce_latest::debounce_latest;),
        interface: "debounce_latest(&mut input: RevisionReceiver<T>, quiet_period: FnMut() -> F).await -> Option<Arc<Revision<T>>> where F: Future<Output = ()>",
        name: "Trailing asynchronous debounce",
        purpose: "Restart a caller-defined quiet-period timer whenever new revision input arrives; deliver the latest input after inactivity or source closure.",
        assumption: "Tokio async executor. The receiver retains one latest value; cancelling the wait consumes revisions already observed.",
        example: "Wait for a quiet interval before running an expensive search.",
        requires: &["runtime.revision_mailbox@0.1.0"],
        aliases: &["async debounce", "debounced search", "coalesce rapid inputs", "wait for quiet period"],
    }
    "runtime.expiring_mailbox@0.1.0" => "expiring_mailbox.rs" {
        binding: stringify!(use app_components::expiring_mailbox::ExpiringMailbox;),
        interface: "ExpiringMailbox::new(ttl_ticks), put(value, now_tick), take(now_tick), peek(now_tick), age_ticks(now_tick)",
        name: "Expiring latest-value mailbox",
        purpose: "Hold a single latest value that expires exactly when its age reaches the time to live.",
        assumption: "Caller supplies nondecreasing ticks. Expired values drop lazily on mutable operations.",
        example: "Keep the freshest sensor reading for thirty ticks of polls.",
        requires: &[],
        aliases: &["expiring mailbox", "ttl latest value", "stale-value mailbox"],
    }
    "runtime.revision_watcher@0.1.0" => "revision_watcher.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::revision_watcher::revision_watcher;),
        interface: "revision_watcher(initial) -> (RevisionPublisher<T>, RevisionWatcher<T>), publish(value) -> u64, wait_for_revision(after).await",
        name: "Revisioned watch channel",
        purpose: "Publish latest values with a revision counter watchers can await.",
        assumption: "Tokio watch channel. Waiting ends with None when the publisher is dropped.",
        example: "Wake renderers only when state actually revisions forward.",
        requires: &[],
        aliases: &["revisioned watch channel", "wait for revision", "versioned latest value"],
    }
    "runtime.coalescing_refresh_worker@0.1.0" => "coalescing_refresh_worker.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.revision_watcher@0.1.0"],
        binding: stringify!(use app_components::coalescing_refresh_worker::coalescing_refresh_worker;),
        interface: "coalescing_refresh_worker(watcher, refresh).await -> u64",
        name: "Coalescing refresh worker",
        purpose: "Refresh from the latest revision, collapsing bursts that arrive during a refresh into one more run.",
        assumption: "Tokio runtime. The initial revision refreshes once at startup; the loop ends when the publisher drops.",
        example: "Rebuild a view after state changes without refreshing per change.",
        requires: &["runtime.revision_watcher@0.1.0"],
        aliases: &["coalescing refresh", "latest revision worker", "debounced rebuild"],
    }
    "runtime.periodic_publisher@0.1.0" => "periodic_publisher.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.revision_watcher@0.1.0", "runtime.shutdown_signal@0.1.0"],
        binding: stringify!(use app_components::periodic_publisher::periodic_publisher;),
        interface: "periodic_publisher(publisher, shutdown, make_interval, sample).await -> u64",
        name: "Periodic revision publisher",
        purpose: "Publish a sampled value as a new revision on each interval until shutdown.",
        assumption: "Tokio runtime. The first publish waits for the first interval; shutdown wins over a pending tick.",
        example: "Publish a metrics snapshot every interval.",
        requires: &["runtime.revision_watcher@0.1.0", "runtime.shutdown_signal@0.1.0"],
        aliases: &["periodic publisher", "sample publisher", "interval revisions"],
    }
    "runtime.debounced_task@0.1.0" => "debounced_task.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::debounced_task::debounced_task;),
        interface: "debounced_task(values, make_quiet, run).await -> u64",
        name: "Debounced watch task",
        purpose: "Run work only after a watch value stays quiet for a caller interval.",
        assumption: "Tokio watch channel. The initial value does not trigger a run.",
        example: "Rebuild an index after edits settle.",
        requires: &[],
        aliases: &["debounced task", "quiet period task", "watch debounce"],
    }
    "runtime.async_cache_refresher@0.1.0" => "async_cache_refresher.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.revision_watcher@0.1.0", "runtime.shutdown_signal@0.1.0"],
        binding: stringify!(use app_components::async_cache_refresher::async_cache_refresher;),
        interface: "async_cache_refresher(publisher, shutdown, make_interval, load).await -> RefreshStats",
        name: "Async cache refresher",
        purpose: "Reload a published value on an interval, keeping the old value when a load fails.",
        assumption: "Tokio runtime. The first load runs immediately; a load in flight at shutdown completes.",
        example: "Refresh a routing table in the background.",
        requires: &["runtime.revision_watcher@0.1.0", "runtime.shutdown_signal@0.1.0"],
        aliases: &["cache refresher", "periodic reload", "background refresh"],
    }
}
