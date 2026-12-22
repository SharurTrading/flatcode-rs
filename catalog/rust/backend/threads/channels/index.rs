modules! {
    "backend.submit_ready_prefix@0.1.0" => "submit_ready_prefix.rs" {
        binding: stringify!(use app_components::submit_ready_prefix::submit_ready_prefix;),
        interface: "submit_ready_prefix(sender:&SyncSender<T>,pending:VecDeque<T>)->Submission<T>",
        name: "Submit ready prefix",
        purpose: "Send the longest currently admissible FIFO prefix through a bounded synchronous channel without blocking.",
        assumption: "Stop on the first full or disconnected response and retain every unsubmitted owned value in original order.",
        example: "submit_ready_prefix(&sender, pending)",
        requires: &[],
        aliases: &["submit ready prefix"],
    }
    "backend.drain_ready_channel@0.1.0" => "drain_ready_channel.rs" {
        binding: stringify!(use app_components::drain_ready_channel::drain_ready_channel;),
        interface: "drain_ready_channel(receiver:&Receiver<T>,limit:NonZeroUsize)->ReadyBatch<T>",
        name: "Drain ready channel",
        purpose: "Drain a bounded prefix of ready synchronous-channel values without waiting for new input.",
        assumption: "Each received item is retained in FIFO order. Empty, disconnected, limit-reached and allocation-failure outcomes are explicit and distinct.",
        example: "drain_ready_channel(&receiver, limit)",
        requires: &[],
        aliases: &["drain ready channel"],
    }
    "backend.work_deque@0.1.0" => "work_deque.rs" {
        binding: stringify!(use app_components::work_deque::WorkDeque;),
        interface: "WorkDeque::new(), push(item), pop() -> Option<T>, steal() -> Option<T>, len()",
        name: "Work-stealing deque",
        purpose: "Let an owner pop its newest work while thieves steal the oldest, under one lock.",
        assumption: "Single-lock deque for modest contention. Pop is LIFO for the owner; steal is FIFO.",
        example: "Balance a thread pool where idle workers steal queued jobs.",
        requires: &[],
        aliases: &["work deque", "work stealing", "steal queue"],
    }
    "backend.sync_priority_channel@0.1.0" => "sync_priority_channel.rs" {
        binding: stringify!(use app_components::sync_priority_channel::SyncPriorityChannel;),
        interface: "SyncPriorityChannel::new(), send(priority, item), recv_timeout(timeout), len()",
        name: "Thread priority channel",
        purpose: "Deliver highest-priority items first between threads, first-in-first-out within a priority.",
        assumption: "The channel is unbounded; the caller bounds production another way.",
        example: "Let control messages overtake bulk work between threads.",
        requires: &[],
        aliases: &["priority channel", "thread priority queue", "prioritized handoff"],
    }
}
