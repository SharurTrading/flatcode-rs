modules! {
    "backend.event_observers@0.1.0" => "event_observers.rs" {
        binding: stringify!(use app_components::event_observers::EventObservers;),
        interface: "EventObservers<'a,K: Ord,T: ?Sized,E>::new(), subscribe(K, F: FnMut(&T) -> Result<(),E> + 'a) -> Result<(),DuplicateObserver<K,F>>, unsubscribe(&K) -> bool, publish(&T) -> Vec<(&K,Result<(),E>)>",
        name: "Synchronous keyed event observers",
        purpose: "Register unique heterogeneous event callbacks, remove subscriptions by key, and invoke all current subscribers in key order with their individual success or failure outcomes.",
        assumption: "Single-threaded synchronous callbacks without recursive registry borrowing. Keys have stable ordering; no replay or queuing. Callback errors keep subscriptions active; callback panics interrupt fanout.",
        example: "Notify local views and audit plugins after a document changes, collecting any observer-specific failure.",
        requires: &[],
        aliases: &["observer pattern", "observer", "pub sub", "publish subscribe callbacks", "event notification", "event listener registry", "synchronous fanout"],
    }
    "backend.message_cascade@0.1.0" => "message_cascade.rs" {
        binding: stringify!(use app_components::message_cascade::message_cascade;),
        interface: "message_cascade(&mut VecDeque<M>, budget: usize, impl FnMut(&M) -> Result<Vec<M>,E>) -> Result<CascadeReport,CascadeFailure<E>>",
        name: "Budgeted follow-up message processing",
        purpose: "Process a FIFO message queue with generated follow-up messages appended at the tail, retain rejected head messages, and report progress and pending work under a caller-selected execution budget.",
        assumption: "Single-owner synchronous queue; caller bounds each handler's output size and ensures failed handlers leave a message safe to retry. Message budget counts successful handling; a zero budget does nothing.",
        example: "Process component notification cascades incrementally, avoiding unbounded recursive event chains.",
        requires: &[],
        aliases: &["breadth first message dispatch", "message pump", "bounded event cascade", "iterative event propagation", "follow-up message queue"],
    }
    "backend.deduplicating_subscriber@0.1.0" => "deduplicating_subscriber.rs" {
        binding: stringify!(use app_components::deduplicating_subscriber::DeduplicatingSubscriber;),
        interface: "DeduplicatingSubscriber::new(window_capacity), on_message(message_id, now_tick, handler) -> Result<SubscriberOutcome, DedupError<K>>",
        name: "Deduplicating subscriber",
        purpose: "Run a message handler only the first time its identity appears inside the dedup window.",
        assumption: "Window rejection returns the identity without running the handler.",
        example: "Process each delivered message once per identity.",
        requires: &["backend.delivery_dedup_window@0.1.0"],
        aliases: &["deduplicating subscriber", "duplicate message filter", "exactly-once subscriber"],
    }
}
