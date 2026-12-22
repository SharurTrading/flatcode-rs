modules! {
    "storage.event_append_version@0.1.0" => "event_append_version.rs" {
        binding: stringify!(use app_components::event_append_version::event_append_version;),
        interface: "event_append_version(events:&mut Vec<T>, expected:usize, incoming:Vec<T>) -> Result<Range<usize>,Vec<T>>",
        name: "Expected-version event append",
        purpose: "Append a batch to one stream only if expected event count matches current stream state, returning rejected events intact.",
        assumption: "Stream is exclusively mutable and zero-based count represents revision. Caller owns persistence.",
        example: "Append events using optimistic concurrency on the current stream revision.",
        requires: &[],
        aliases: &["expected stream version", "optimistic event append"],
    }
    "storage.event_replay_window@0.1.0" => "event_replay_window.rs" {
        binding: stringify!(use app_components::event_replay_window::event_replay_window;),
        interface: "event_replay_window(first_retained:u64,length:usize,next:u64,limit:NonZeroUsize) -> Option<Range<usize>>",
        name: "Retained event replay window",
        purpose: "Translate an exclusive next event offset to a bounded page in retained history while detecting pruned or future cursors.",
        assumption: "Offsets start at zero; first_retained + length is exclusive end and must be representable.",
        example: "Slice a retained log safely for replay by absolute offset.",
        requires: &[],
        aliases: &["event page offsets", "retained log cursor"],
    }
    "storage.consumer_cursor@0.1.0" => "consumer_cursor.rs" {
        binding: stringify!(use app_components::consumer_cursor::ConsumerCursor;),
        interface: "ConsumerCursor::new(next), advance(start,count), next()",
        name: "Exact event batch cursor advancement",
        purpose: "Advance an exclusive next-event cursor only for the expected contiguous applied batch.",
        assumption: "Caller advances after durable effects are committed. Offsets count absolute event positions.",
        example: "Persist a consumer checkpoint only after its batch completes.",
        requires: &[],
        aliases: &["consumer offsets", "checkpoint advance"],
    }
    "storage.retained_event_log@0.1.0" => "retained_event_log.rs" {
        binding: stringify!(use app_components::retained_event_log::RetainedEventLog;),
        interface: "RetainedEventLog<T>::new(first), append(expected,events), page(next,limit), prune_before(next)",
        name: "In-memory event log with retained history",
        purpose: "Compose append and replay window semantics with explicit prefix pruning without renumbering absolute event offsets.",
        assumption: "Single owner; exclusive head must fit u64; pruning is authorized by caller's persisted checkpoint policy.",
        example: "Maintain an incremental replay log with explicit pruning.",
        requires: &["storage.event_replay_window@0.1.0"],
        aliases: &["retained event stream", "log replay and pruning"],
    }
    "storage.checkpointed_projection@0.1.0" => "checkpointed_projection.rs" {
        binding: stringify!(use app_components::checkpointed_projection::CheckpointedProjection;),
        interface: "CheckpointedProjection<S>::new(state,next), apply(start,events,reduce), state(), next()",
        name: "Atomic fallible event projection",
        purpose: "Apply batches on isolated candidate state and advance cursor only when every event application succeeds.",
        assumption: "Projection state clone must be independent by value; reducer has no side effects outside candidate state.",
        example: "Rebuild a read model from events without leaving a partially applied batch on reducer error.",
        requires: &["storage.consumer_cursor@0.1.0"],
        aliases: &["transactional projection", "event replay checkpoint"],
    }
    "storage.snapshot_replay_choice@0.1.0" => "snapshot_replay_choice.rs" {
        binding: stringify!(use app_components::snapshot_replay_choice::snapshot_replay_choice;),
        interface: "snapshot_replay_choice(snapshots:&[u64],first_retained:u64,head:u64) -> Option<usize>",
        name: "Latest usable projection snapshot selection",
        purpose: "Select the newest snapshot whose following events remain replayable within retained history.",
        assumption: "Snapshots record exclusive next event offsets. Snapshot state and event stream share identity and consistent offsets.",
        example: "Choose the latest recoverable checkpoint to seed a projection rebuild.",
        requires: &[],
        aliases: &["snapshot recovery plan", "projection restore"],
    }
    "storage.event_checkpoint_policy@0.1.0" => "event_checkpoint_policy.rs" {
        binding: stringify!(use app_components::event_checkpoint_policy::event_checkpoint_policy;),
        interface: "event_checkpoint_policy(checkpoint,head,saved_at,now,events:NonZeroU64,ticks:NonZeroU64) -> Option<bool>",
        name: "Event-count and age checkpoint policy",
        purpose: "Choose when to persist a projection checkpoint from pending event count or elapsed time.",
        assumption: "Checkpoint position and observed head use same stream offsets. Clock tick unit consistent. Caller persists before resetting baseline.",
        example: "Checkpoint on event volume or maximum dirty age.",
        requires: &[],
        aliases: &["checkpoint cadence", "snapshot policy"],
    }
    "storage.stream_lag@0.1.0" => "stream_lag.rs" {
        binding: stringify!(use app_components::stream_lag::stream_lag;),
        interface: "stream_lag(offset:u64,first:u64,head:u64) -> Option<StreamLag>",
        name: "Per-consumer retained history lag report",
        purpose: "Classify consumer offsets as current, replayable behind, pruned behind, or ahead and report event difference.",
        assumption: "Consumer offsets and retained history bounds refer to one authoritative stream.",
        example: "Report consumers that need normal catchup or snapshot recovery.",
        requires: &[],
        aliases: &["consumer lag monitoring", "stream retention status"],
    }
    "storage.replay_projection_page@0.1.0" => "replay_projection_page.rs" {
        binding: stringify!(use app_components::replay_projection_page::replay_projection_page;),
        interface: "replay_projection_page(log,projection,limit,reduce) -> Result<usize,ReplayError<E>>",
        name: "Checkpointed retained log replay",
        purpose: "Apply one bounded retained event page into a checkpointed projection, preserving both projection and cursor on reducer error or unavailable history.",
        assumption: "Single owner of projection, retained log same stream; projection state clones by value and reducer has no external effects.",
        example: "Incrementally catch a materialized read model up with a retained log.",
        requires: &["storage.retained_event_log@0.1.0", "storage.checkpointed_projection@0.1.0"],
        aliases: &["bounded projection replay", "projection catchup"],
    }
    "storage.consumer_group@0.1.0" => "consumer_group.rs" {
        binding: stringify!(use app_components::consumer_group::ConsumerGroup;),
        interface: "ConsumerGroup::new(), join(member, committed_offset), commit(&member, offset), group_offset(), lag(&member, head_offset), lagging_members(head_offset, max_lag)",
        name: "Consumer group offsets",
        purpose: "Track committed offsets per group member and expose the group minimum and per-member lag.",
        assumption: "Commits only advance; rejoining replaces the offset. Lagging member order is unspecified.",
        example: "Report the offset a consumer group can safely checkpoint.",
        requires: &[],
        aliases: &["consumer group", "group offset", "member lag", "committed offsets"],
    }
    "storage.snapshot_trigger@0.1.0" => "snapshot_trigger.rs" {
        binding: stringify!(use app_components::snapshot_trigger::SnapshotTrigger;),
        interface: "SnapshotTrigger::new(every_events, every_bytes, every_ticks), record_append(events, bytes, now), should_snapshot(now), mark_snapshot(now)",
        name: "Snapshot trigger policy",
        purpose: "Fire when appends since the last snapshot reach an event, byte, or tick threshold.",
        assumption: "A zero threshold disables that dimension. An idle trigger never fires on ticks alone.",
        example: "Snapshot a projection every ten thousand events or five minutes.",
        requires: &[],
        aliases: &["snapshot policy", "snapshot threshold", "checkpoint trigger"],
    }
}
