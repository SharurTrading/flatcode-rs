modules! {
    "backend.delivery_tracker@0.1.0" => "delivery_tracker.rs" {
        binding: stringify!(use app_components::delivery_tracker::DeliveryTracker;),
        interface: "DeliveryTracker::new(recipients), record(&key, receipt), counts(), pending()",
        name: "Idempotent per-recipient delivery receipts",
        purpose: "Track fixed recipients with immutable terminal outcomes, rejecting conflicting or unknown receipts and deduplicating repeats.",
        assumption: "Recipient IDs are unique after deduplication; terminal failures cannot become success within the same tracker.",
        example: "Track one event's delivery to multiple sinks.",
        requires: &[],
        aliases: &["multi recipient delivery", "receipt tracker", "delivery acknowledgement status", "deduplicate receipts"],
    }
    "backend.delivery_quorum@0.1.0" => "delivery_quorum.rs" {
        binding: stringify!(use app_components::delivery_quorum::delivery_quorum;),
        interface: "delivery_quorum(counts: DeliveryCounts, required: NonZeroUsize) -> Result<QuorumStatus, InvalidQuorum>",
        name: "Minimum-success delivery quorum",
        purpose: "Classify reached, still attainable and impossible delivery thresholds from deduplicated terminal receipt counts.",
        assumption: "Counts belong to one fixed recipient set; threshold positive and at most total count.",
        example: "Stop waiting if enough recipients delivered or the remaining recipients cannot satisfy quorum.",
        requires: &["backend.delivery_tracker@0.1.0"],
        aliases: &["delivery quorum", "minimum success receipts", "quorum impossible", "quorum threshold"],
    }
}
