modules! {
    "backend.batch_buffer@0.1.0" => "batch_buffer.rs" {
        binding: stringify!(use app_components::batch_buffer::BatchBuffer;),
        interface: "BatchBuffer::new(max_items, max_age_ticks), push(item, now_tick) -> Result<Option<Vec<T>>, PushError<T>>, poll(now_tick) -> Result<Option<Vec<T>>, ClockMovedBackward>",
        name: "Batch by size or time",
        purpose: "Flush ordered items on reaching the item limit or the oldest item age.",
        assumption: "Positive bounds and a monotonic clock with a consistent tick unit. Poll during quiet periods. A triggering push joins the batch.",
        example: "Flush buffered telemetry even when incoming events slow down.",
        requires: &[],
        aliases: &[
            "batch events",
            "size or age",
            "timed flush",
            "batch timeout",
        ],
    }
    "backend.bounded_queue@0.1.0" => "bounded_queue.rs" {
        binding: stringify!(use app_components::bounded_queue::BoundedQueue;),
        interface: "BoundedQueue::new(capacity), try_push(item), pop()",
        name: "Bounded FIFO queue",
        purpose: "Preserve insertion order and return rejected items when full.",
        assumption: "Positive capacity. The caller owns synchronization and retries.",
        example: "Keep a batch of pending requests without silently discarding any.",
        requires: &[],
        aliases: &["bounded queue", "fifo", "backpressure"],
    }
    "backend.ring_buffer@0.1.0" => "ring_buffer.rs" {
        binding: stringify!(use app_components::ring_buffer::RingBuffer;),
        interface: "RingBuffer::new(capacity), push(item), pop(), iter()",
        name: "Recent history ring buffer",
        purpose: "Keep the most recent entries in order and return the oldest on eviction.",
        assumption: "Positive capacity. The caller handles displaced entries.",
        example: "Keep the last 50 activity messages.",
        requires: &[],
        aliases: &["ring buffer", "circular buffer", "rolling history", "fixed size log", "latest entries"],
    }
}
