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
}
