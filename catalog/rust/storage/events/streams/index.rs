modules! {
    "storage.event_history@0.1.0" => "event_history.rs" {
        binding: stringify!(use app_components::event_history::EventHistory;),
        interface: "EventHistory<T>::new(capacity: NonZeroUsize); append(event: T) -> Result<u64,T>; after(cursor, limit) -> Result<Vec<&HistoryEvent<T>>,HistoryError>; latest()",
        name: "Bounded event replay history",
        purpose: "Retain recent sequenced events and reject expired or future replay cursors.",
        assumption: "In-memory retention; events beyond capacity are evicted. Caller handles recovery from an expired cursor.",
        example: "Replay recently emitted events to a reconnecting subscriber.",
        requires: &[],
        aliases: &[
            "event replay buffer",
            "retained event log",
            "subscription history",
            "event cursor",
        ],
    }
    "storage.filtered_event_page@0.1.0" => "filtered_event_page.rs" {
        binding: stringify!(use app_components::filtered_event_page::filtered_event_page;),
        interface: "filtered_event_page(history: &EventHistory<T>, cursor: u64, scan_limit: NonZeroUsize, include) -> Result<FilteredEventPage<T>,HistoryError>",
        name: "Filtered replay with scanned cursor",
        purpose: "Filter a bounded history scan while advancing the cursor through inspected events, including unmatched ones.",
        assumption: "Predicate sees events in order; scan limit bounds examined events. Expired cursor recovery is external.",
        example: "Pull only relevant events while marking skipped events inspected.",
        requires: &["storage.event_history@0.1.0"],
        aliases: &[
            "filtered subscription",
            "event scan cursor",
            "filter replay",
            "event polling",
        ],
    }
    "storage.stream_events@0.1.0" => "stream_events.rs" {
        binding: stringify!(use app_components::stream_events::StreamEvents;),
        interface: "StreamEvents<K,T>::default(); append(stream, expected, events) -> Result<u64,(StreamAppendError,Vec<T>)>; revision(stream); after(cursor,limit); stream_after(stream,revision)",
        name: "Optimistic multi-stream event history",
        purpose: "Append nonempty batches with a per-stream expected revision and assign global replay positions.",
        assumption: "In-memory event history; global future cursors are empty and stream queries scan stored events.",
        example: "Append events to separate aggregate streams and replay in global order.",
        requires: &[],
        aliases: &[
            "event sourcing",
            "aggregate stream",
            "event store",
            "stream revision",
            "global event sequence",
        ],
    }
    "storage.event_store@0.1.0" => "event_store.rs" {
        binding: stringify!(use app_components::event_store::EventStore;),
        interface: "EventStore::new(), append(stream, expected_version, events), read_stream(&stream, from_version, max), read_all(from_position, max)",
        name: "In-memory event store",
        purpose: "Append event batches under optimistic-concurrency expectations with per-stream versions and global order.",
        assumption: "Versions count events; an absent stream is version 0. Every append error returns the batch unchanged.",
        example: "Append to an order stream only at the version the handler read.",
        requires: &[],
        aliases: &["event store", "optimistic append", "expected version"],
    }
    "storage.stream_compaction@0.1.0" => "stream_compaction.rs" {
        binding: stringify!(use app_components::stream_compaction::compact_indexes;),
        interface: "compact_indexes(events, key_of) -> Vec<usize>, compact_by_key(events, key_of) -> Vec<T>",
        name: "Last-event-per-key compaction",
        purpose: "Select only the last event per key, preserving their original order.",
        assumption: "Selection is stable by last occurrence position.",
        example: "Compact a change log before snapshotting current state.",
        requires: &[],
        aliases: &["stream compaction", "log compaction", "last event per key"],
    }
    "storage.event_subscription@0.1.0" => "event_subscription.rs" {
        binding: stringify!(use app_components::event_subscription::EventSubscription;),
        interface: "EventSubscription::new(), join(member, from_position), poll(store, member, max), poll_and_commit(store, member, max), commit(member, position), group_position()",
        name: "Group event subscription",
        purpose: "Poll global event-store positions per group member with explicit commits.",
        assumption: "Polling never commits; redelivery follows until commit advances the member offset.",
        example: "Feed competing projectors from one event store safely.",
        requires: &["storage.event_store@0.1.0", "storage.consumer_group@0.1.0"],
        aliases: &["event subscription", "consumer group polling", "catch-up subscription"],
    }
}
