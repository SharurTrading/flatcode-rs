modules! {
    "runtime.retained_batch_receive@0.1.0" => "retained_batch_receive.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::retained_batch_receive::RetainedBatchReceive;),
        interface: "RetainedBatchReceive<T>::new(limit), collect(&mut receiver, deadline).await, take()",
        name: "Cancellation-safe batch accumulation",
        purpose: "Receive messages until count, deadline, or closure while retaining previously received messages across cancellation.",
        assumption: "Tokio async executor and mpsc channel. Caller owns accumulator and drains completed batches. Deadline supplied by caller.",
        example: "Resume partially accumulated batch after a select branch cancels collection.",
        requires: &[],
        aliases: &["cancellation safe batch receive", "persistent batch accumulator"],
    }
    "runtime.send_pending_item@0.1.0" => "send_pending_item.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::send_pending_item::send_pending_item;),
        interface: "send_pending_item(sender:&mpsc::Sender<T>,pending:&mut Option<T>,deadline:impl Future<Output=()>) -> SendOutcome",
        name: "Cancellation-safe bounded send admission",
        purpose: "Keep an item in caller-owned pending storage until a channel slot is reserved, including deadline or future cancellation.",
        assumption: "Tokio mpsc channel and async executor. Successful send means queued, not consumed. Caller owns pending item.",
        example: "Retry an unsent command after a cancelled or timed-out admission.",
        requires: &[],
        aliases: &["recoverable async send", "cancel safe queue admission"],
    }
    "runtime.coalesced_replies@0.1.0" => "coalesced_replies.rs" {
        binding: stringify!(use app_components::coalesced_replies::CoalescedReplies;),
        interface: "CoalescedReplies<K,V>::new(keys,waiters), subscribe(key), complete(&key,value)",
        name: "Coalesced request reply fanout",
        purpose: "Join concurrent identical-key requests to one operation and publish a shared result to all active waiters, bounded by keys and waiters.",
        assumption: "Single owner; same key must mean identical operation. Caller starts one operation per leader and completes once; no reuse before late completion impossible.",
        example: "Deduplicate concurrent expensive reads while each caller retains its own receiver.",
        requires: &[],
        aliases: &["coalesced async requests", "single flight response fanout"],
    }
    "runtime.first_successful_task@0.1.0" => "first_successful_task.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::first_successful_task::first_successful_task;),
        interface: "first_successful_task(inputs,parallelism,map).await -> Result<T,Vec<TaskFailure<E>>>",
        name: "Bounded first-success race",
        purpose: "Start bounded speculative alternatives, return first successful result, or report all observed failures, cancelling and joining remaining tasks on success.",
        assumption: "Finite input; active Tokio runtime. Operations must tolerate cancellation and run independently. Join failures are returned separately from operation errors.",
        example: "Query independent redundant read sources and stop outstanding alternatives on success.",
        requires: &[],
        aliases: &["first successful async operation", "bounded hedged read"],
    }
    "runtime.single_flight@0.1.0" => "single_flight.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::single_flight::SingleFlight;),
        interface: "SingleFlight::new(), call(key, make_future).await -> Option<V>",
        name: "Single-flight request sharing",
        purpose: "Share one in-flight async computation per key among concurrent callers.",
        assumption: "Tokio runtime. Followers get None when the leader vanishes without publishing; retrying is the caller's choice.",
        example: "Compute an expensive report once for many simultaneous requesters.",
        requires: &[],
        aliases: &["single flight", "request deduplication", "shared computation"],
    }
    "runtime.async_priority_queue@0.1.0" => "async_priority_queue.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::async_priority_queue::AsyncPriorityQueue;),
        interface: "AsyncPriorityQueue::new(), send(priority, item).await, recv().await, len().await",
        name: "Async priority queue",
        purpose: "Deliver highest-priority items first to async receivers, first-in-first-out within a priority.",
        assumption: "Tokio runtime. The queue is unbounded; bound production elsewhere.",
        example: "Let control work overtake bulk jobs in an async service.",
        requires: &[],
        aliases: &["async priority queue", "priority channel async", "prioritized work queue"],
    }
    "runtime.fanout_quorum_client@0.1.0" => "fanout_quorum_client.rs" {
        completion: Asynchronous,
        binding: stringify!(use app_components::fanout_quorum_client::quorum_collect;),
        interface: "quorum_collect(receivers, quorum, deadline).await -> Option<R>",
        name: "Fan-out quorum client",
        purpose: "Collect replica replies until enough agree on one value or the deadline passes.",
        assumption: "Tokio runtime. Returning early or cancelling aborts the remaining receiver tasks.",
        example: "Read a value two of three replicas agree on, fast.",
        requires: &["backend.quorum_value@0.1.0"],
        aliases: &["quorum client", "fan-out read", "replica quorum"],
    }
}
