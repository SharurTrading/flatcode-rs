modules! {
    "backend.recoverable_front_queue@0.1.0" => "recoverable_front_queue.rs" {
        binding: stringify!(use app_components::recoverable_front_queue::recoverable_front;),
        interface: "recoverable_front<T,R,E>(queue:&mut VecDeque<T>,operation:FnOnce(T)->Result<R,(T,E)>)->Result<Option<R>,E>",
        name: "Recoverable front queue",
        purpose: "Process exactly the front queue item, restoring its ownership and queue position on caller-reported failure.",
        assumption: "Operation consumes an item and returns it together with its error when retry is possible; empty queue produces valid absence.",
        example: "recoverable_front(&mut queue, operation)",
        requires: &[],
        aliases: &["recoverable front queue"],
    }
    "backend.top_k_tracker@0.1.0" => "top_k_tracker.rs" {
        binding: stringify!(use app_components::top_k_tracker::TopKTracker;),
        interface: "TopKTracker::new(k), offer(item, score) -> OfferOutcome<T>, top(), threshold()",
        name: "Bounded top-K tracker",
        purpose: "Keep the K highest-scored items, returning displaced or rejected offers to the caller.",
        assumption: "Earlier offers win score ties. Rejected and displaced items are never dropped silently.",
        example: "Track the ten slowest requests without storing them all.",
        requires: &[],
        aliases: &["top k tracker", "highest scores", "bounded leaderboard"],
    }
}
