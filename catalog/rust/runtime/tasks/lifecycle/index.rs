modules! {
    "runtime.shutdown_signal@0.1.0" => "shutdown_signal.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::shutdown_signal::shutdown_signal;),
        interface: "shutdown_signal() -> (ShutdownTrigger, ShutdownListener); trigger.drain(), trigger.abort(), listener.wait_for_shutdown().await, listener.wait_for_abort().await",
        name: "Monotonic shutdown signal",
        purpose: "Broadcast drain and abort requests with escalation that cannot revert and explicit abort when controllers disconnect.",
        assumption: "Tokio sync and async executor. Keep a trigger alive until draining finishes.",
        example: "Tell a worker service to close admission and later escalate to abort if needed.",
        requires: &[],
        aliases: &["graceful shutdown", "cancellation signal", "shutdown broadcast", "shutdown escalation"],
    }
    "runtime.owned_task@0.1.0" => "owned_task.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::owned_task::OwnedTask;),
        interface: "OwnedTask::spawn(future: impl Future<Output = T> + Send + 'static), join().await, abort(), abort_and_join().await",
        name: "Abort-on-drop owned task",
        purpose: "Retain a spawned task until it is explicitly joined or cancelled by its owner; joining can be retried after cancelling the wait.",
        assumption: "Active Tokio runtime required for spawning. Drop requests cancellation; abort_and_join observes final outcome.",
        example: "Own an interactive background task and stop it when its UI closes.",
        requires: &[],
        aliases: &["abort on drop", "owned task handle", "cancel task", "join task lifecycle"],
    }
    "runtime.task_grace_period@0.1.0" => "task_grace_period.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.owned_task@0.1.0"],
        binding: stringify!(use app_components::task_grace_period::task_grace_period;),
        interface: "task_grace_period(&mut task, deadline: impl Future<Output = ()>).await -> GraceOutcome<T>",
        name: "Deadline-bounded task shutdown",
        purpose: "Wait for an owned task to finish until grace expires, then request cancellation and join its actual outcome.",
        assumption: "Tokio async executor. Signal graceful shutdown before waiting; abort does not preempt noncooperative work.",
        example: "Allow a background worker to finish before requesting forced cancellation.",
        requires: &["runtime.owned_task@0.1.0"],
        aliases: &["shutdown timeout", "abort after grace period", "wait before abort", "join after cancellation"],
    }
    "runtime.task_supervisor@0.1.0" => "task_supervisor.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.owned_task@0.1.0", "runtime.shutdown_signal@0.1.0"],
        binding: stringify!(use app_components::task_supervisor::task_supervisor;),
        interface: "task_supervisor(shutdown, factory: FnMut() -> F, delays: IntoIterator<Item = D>).await -> SupervisorExit<T, E> where F: Future<Output = Result<T, E>> + Send + 'static, D: Future<Output = ()>",
        name: "Bounded task restart supervisor",
        purpose: "Restart a task returning an error with a caller-supplied schedule; expose terminal joins and support drain and abort.",
        assumption: "Active Tokio runtime, finite delay schedule, repeatable cancellation-safe work. Panics and external cancellations terminate supervision.",
        example: "Restart a failed connection refresh after a bounded delay schedule.",
        requires: &["runtime.owned_task@0.1.0", "runtime.shutdown_signal@0.1.0"],
        aliases: &["restart failed task", "task supervisor", "worker restart", "bounded restart schedule"],
    }
    "runtime.restart_policy@0.1.0" => "restart_policy.rs" {
        binding: stringify!(use app_components::restart_policy::RestartPolicy;),
        interface: "RestartPolicy::new(max_restarts, window_ticks, stable_ticks), record_started(now_tick), record_failure(now_tick) -> RestartDecision, failure_count(now_tick)",
        name: "Restart budget policy",
        purpose: "Allow restarts up to a per-window failure budget, forgiving history after a stable run.",
        assumption: "The caller records every start and supplies nondecreasing ticks. Zero stable ticks treats any recorded run as stable.",
        example: "Restart a worker at most three times per minute unless it ran cleanly for five.",
        requires: &[],
        aliases: &["restart policy", "restart budget", "crash-loop guard", "stability reset"],
    }
    "runtime.shutdown_coordinator@0.1.0" => "shutdown_coordinator.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.owned_task@0.1.0", "runtime.shutdown_signal@0.1.0", "runtime.task_grace_period@0.1.0"],
        binding: stringify!(use app_components::shutdown_coordinator::coordinate_shutdown;),
        interface: "coordinate_shutdown(&trigger, tasks, make_deadline).await -> Vec<GraceOutcome<T>>",
        name: "Coordinated graceful shutdown",
        purpose: "Signal drain once, then give each owned task its own grace deadline before abort.",
        assumption: "Tokio runtime. Grace applies per task sequentially; outcomes are reported in task order.",
        example: "Shut a worker service down without dropping in-flight work silently.",
        requires: &["runtime.owned_task@0.1.0", "runtime.shutdown_signal@0.1.0", "runtime.task_grace_period@0.1.0"],
        aliases: &["coordinated shutdown", "drain all tasks", "graceful shutdown sequence"],
    }
    "runtime.graceful_service@0.1.0" => "graceful_service.rs" {
        completion: Asynchronous,
        async_inputs: &["runtime.owned_task@0.1.0", "runtime.shutdown_signal@0.1.0", "runtime.task_grace_period@0.1.0"],
        binding: stringify!(use app_components::graceful_service::graceful_service;),
        interface: "graceful_service(main, listener, make_grace).await -> ServiceExit<T>",
        name: "Graceful single-service runner",
        purpose: "Run one service future to completion, or drain it through a grace period when shutdown arrives.",
        assumption: "Tokio runtime. Early completion wins over a later shutdown signal.",
        example: "Run a service main loop with a bounded shutdown path.",
        requires: &["runtime.owned_task@0.1.0", "runtime.shutdown_signal@0.1.0", "runtime.task_grace_period@0.1.0"],
        aliases: &["graceful service", "service runner", "drain main task"],
    }
}
