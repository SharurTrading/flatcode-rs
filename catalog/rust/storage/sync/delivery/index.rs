modules! {
    "storage.ack_window@0.1.0" => "ack_window.rs" {
        binding: stringify!(use app_components::ack_window::AckWindow;),
        interface: "AckWindow::new(through: u64, lookahead: NonZeroU64); acknowledge(sequence: u64) -> AckOutcome; through()",
        name: "Out-of-order acknowledgement window",
        purpose: "Track bounded out-of-order receipts, suppress duplicates and advance only through contiguous accepted sequences.",
        assumption: "Receipts must correspond to accepted events. Caller persists receipts if crash recovery is required.",
        example: "Accept parallel delivery completion while reporting a contiguous acknowledgement.",
        requires: &[],
        aliases: &[
            "acknowledgement watermark",
            "out of order delivery",
            "sequence gap",
            "bounded receipt window",
        ],
    }
    "storage.sequence_inbox@0.1.0" => "sequence_inbox.rs" {
        binding: stringify!(use app_components::sequence_inbox::SequenceInbox;),
        interface: "SequenceInbox::default(), from_checkpoint(acknowledged); classify(sequence) -> Delivery; receive(sequence, apply) -> Result<Delivery,E>",
        name: "Ordered delivery checkpoint",
        purpose: "Suppress duplicate acknowledged deliveries, reject gaps and advance after successful application.",
        assumption: "Checkpoint tracks one contiguous stream. Crash-safe deduplication requires caller-atomic effect and persisted checkpoint; callback handles failed effects.",
        example: "Process the next incoming event and retry failed deliveries.",
        requires: &[],
        aliases: &[
            "idempotent receiver",
            "inbox",
            "delivery deduplication",
            "ordered messages",
            "receive sequence",
        ],
    }
    "storage.sequence_outbox@0.1.0" => "sequence_outbox.rs" {
        binding: stringify!(use app_components::sequence_outbox::SequenceOutbox;),
        interface: "SequenceOutbox<T>::default(); enqueue(message: T) -> Result<u64,T>; pending(); acknowledge(through: u64) -> bool",
        name: "Pending sequenced delivery",
        purpose: "Assign contiguous delivery identifiers and retain pending messages until cumulative acknowledgement.",
        assumption: "In-memory outbox; caller persists messages and counters when needed and supplies only valid receiver acknowledgements.",
        example: "Retry unacknowledged offline messages in original order.",
        requires: &[],
        aliases: &[
            "outbox",
            "pending messages",
            "cumulative ack",
            "retry synchronization",
            "delivery queue",
        ],
    }
    "storage.validate_change_page@0.1.0" => "validate_change_page.rs" {
        binding: stringify!(use app_components::validate_change_page::validate_change_page;),
        interface: "validate_change_page(cursor: u64, endpoint: u64, revisions: impl IntoIterator<Item=u64>) -> Result<u64, ChangePageError>",
        name: "Validate synchronization page revisions",
        purpose: "Validate contiguous changes bounded by an advertised endpoint and reject pages without progress.",
        assumption: "Endpoint is a fixed pull watermark. Caller atomically accepts content and persists the cursor.",
        example: "Check a downloaded change page before applying it.",
        requires: &[],
        aliases: &[
            "sync page",
            "pull cursor",
            "incremental change validation",
            "page watermark",
            "revision gap",
        ],
    }
    "storage.retransmission_queue@0.1.0" => "retransmission_queue.rs" {
        binding: stringify!(use app_components::retransmission_queue::RetransmissionQueue;),
        interface: "RetransmissionQueue::track(key, payload, now_tick), due(now_tick, timeout_ticks), mark_sent(&key, now_tick), ack(&key)",
        name: "Retransmission tracking queue",
        purpose: "Track unacknowledged payloads until they are acked or due for resend.",
        assumption: "First send counts as attempt 1. Due keys come back in insertion order; scans suit small in-flight windows.",
        example: "Resend sync payloads unacked for fifty ticks.",
        requires: &[],
        aliases: &["retransmission queue", "unacked payloads", "resend tracking"],
    }
}
