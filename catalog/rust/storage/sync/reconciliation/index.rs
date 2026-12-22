modules! {
    "storage.missing_sequence_ranges@0.1.0" => "missing_sequence_ranges.rs" {
        binding: stringify!(use app_components::missing_sequence_ranges::missing_sequence_ranges;),
        interface: "missing_sequence_ranges(first:u64,last:u64,received:&[u64]) -> Option<Vec<RangeInclusive<u64>>>",
        name: "Missing sequence range detection",
        purpose: "Find inclusive gaps within an expected sequence window, handling duplicate and out-of-window observations.",
        assumption: "Sequence numbers are unsigned and observations may be unordered.",
        example: "Request only missing sequence ranges for retransmission.",
        requires: &[],
        aliases: &["gap detection", "sequence reconciliation"],
    }
    "storage.replica_pull_plan@0.1.0" => "replica_pull_plan.rs" {
        binding: stringify!(use app_components::replica_pull_plan::replica_pull_plan;),
        interface: "replica_pull_plan(cursor,first_retained,head) -> Option<PullPlan>",
        name: "Retained history pull plan",
        purpose: "Choose incremental replay or full snapshot when a consumer is behind retained authoritative history.",
        assumption: "Positions are inclusive last applied revision; source uses contiguous revisions. First retained revision is the oldest replayable event.",
        example: "Decide whether a consumer can catch up using the retained log.",
        requires: &[],
        aliases: &["snapshot fallback", "incremental replication"],
    }
    "storage.replica_watermark@0.1.0" => "replica_watermark.rs" {
        binding: stringify!(use app_components::replica_watermark::replica_watermark;),
        interface: "replica_watermark(required: &BTreeSet<R>, acknowledged: &BTreeMap<R,u64>, head:u64) -> Option<u64>",
        name: "Safe replication retention watermark",
        purpose: "Select the lowest durable acknowledgement across every required replica; missing or impossible acknowledgements block pruning.",
        assumption: "Caller supplies complete current replica roster and authoritative head; revisions are comparable across consumers.",
        example: "Only prune history through a position observed by every required replica.",
        requires: &[],
        aliases: &["replica low watermark", "retention safety"],
    }
    "storage.tombstone_pruning@0.1.0" => "tombstone_pruning.rs" {
        binding: stringify!(use app_components::tombstone_pruning::tombstone_pruning;),
        interface: "tombstone_pruning(tombstones:&mut BTreeMap<K,u64>,required,acknowledged,head) -> Option<Vec<K>>",
        name: "Replica acknowledged tombstone collection",
        purpose: "Remove deletion markers only through the complete required replica watermark.",
        assumption: "There is one authoritative revision sequence; replicas cannot resurrect deleted records from history at or below their durable acknowledgement.",
        example: "Remove safe tombstones, leaving every pending deletion marker intact.",
        requires: &["storage.replica_watermark@0.1.0"],
        aliases: &["tombstone garbage collection", "deletion retention"],
    }
    "storage.replica_checkpoint_table@0.1.0" => "replica_checkpoint_table.rs" {
        binding: stringify!(use app_components::replica_checkpoint_table::ReplicaCheckpointTable;),
        interface: "ReplicaCheckpointTable<R>::new(required), acknowledge(&replica, revision, head), watermark(head)",
        name: "Monotone replica acknowledgement table",
        purpose: "Record progress for a fixed replica roster, rejecting regressions and unknown replica identities.",
        assumption: "One authority and stable roster for table lifetime; acknowledged positions are durable and contiguous.",
        example: "Compute a safe pruning watermark after replica progress updates.",
        requires: &["storage.replica_watermark@0.1.0"],
        aliases: &["replica acknowledgement", "checkpoint roster"],
    }
    "storage.record_revision_delta@0.1.0" => "record_revision_delta.rs" {
        binding: stringify!(use app_components::record_revision_delta::record_revision_delta;),
        interface: "record_revision_delta(local:&BTreeMap<K,u64>,remote:&BTreeMap<K,u64>) -> (Vec<&K>,Vec<&K>)",
        name: "Revision-index reconciliation",
        purpose: "Identify missing or older records on either side without comparing payloads.",
        assumption: "A record revision uniquely identifies its authoritative content; deletion markers remain represented by revision entries.",
        example: "Plan record transfers in both directions from revision summaries.",
        requires: &[],
        aliases: &["revision comparison", "repair stale replicas"],
    }
    "storage.snapshot_replace_guard@0.1.0" => "snapshot_replace_guard.rs" {
        binding: stringify!(use app_components::snapshot_replace_guard::snapshot_replace_guard;),
        interface: "snapshot_replace_guard(current:&mut (u64,T), incoming:(u64,T)) -> Result<bool,(u64,T)>",
        name: "Monotone authoritative snapshot replacement",
        purpose: "Replace a snapshot only with newer authoritative state; duplicate revision mismatches signal inconsistent content.",
        assumption: "A revision identifies the full immutable snapshot. Exclusive access; source revision strictly increases on change.",
        example: "Install a fresh snapshot without rolling back newer local state.",
        requires: &[],
        aliases: &["snapshot generation check", "snapshot regression"],
    }
    "storage.replay_prefix@0.1.0" => "replay_prefix.rs" {
        binding: stringify!(use app_components::replay_prefix::replay_prefix;),
        interface: "replay_prefix(cursor:u64,revisions:&[u64]) -> Option<Range<usize>>",
        name: "Contiguous replay prefix validation",
        purpose: "Skip already-applied events and return the exact contiguous new suffix only after validating sequence order.",
        assumption: "Input page is sorted strictly ascending, one event per revision. Cursor is last applied revision.",
        example: "Safely retry an event page after a lost acknowledgement.",
        requires: &[],
        aliases: &["replay deduplication", "contiguous event validation"],
    }
    "storage.causal_ready@0.1.0" => "causal_ready.rs" {
        binding: stringify!(use app_components::causal_ready::event_is_ready;),
        interface: "event_is_ready(applied, origin, event_vector) -> bool, next_expected(applied, origin) -> Option<u64>",
        name: "Causal delivery readiness",
        purpose: "Decide whether an event is next from its origin with every dependency already applied.",
        assumption: "Missing counters count as zero. Readiness is exact-next from the origin, not merely not-from-the-future.",
        example: "Hold a replicated operation until its causal predecessors arrive.",
        requires: &["storage.version_vector@0.1.0"],
        aliases: &["causal delivery", "vector clock readiness", "dependency check"],
    }
    "storage.checkpoint_negotiation@0.1.0" => "checkpoint_negotiation.rs" {
        binding: stringify!(use app_components::checkpoint_negotiation::negotiate_checkpoint;),
        interface: "negotiate_checkpoint(local, remote) -> Negotiation",
        name: "Checkpoint negotiation",
        purpose: "Find two replicas' highest agreed checkpoint or their fork point.",
        assumption: "Inputs are sorted ascending by sequence in the same sequence space.",
        example: "Agree where two replicas can resume syncing.",
        requires: &[],
        aliases: &["checkpoint negotiation", "fork detection", "common checkpoint"],
    }
    "storage.checkpoint_sync_planner@0.1.0" => "checkpoint_sync_planner.rs" {
        binding: stringify!(use app_components::checkpoint_sync_planner::plan_sync;),
        interface: "plan_sync(local, remote, remote_segments) -> SyncPlan<I>",
        name: "Checkpoint sync planner",
        purpose: "Negotiate a common checkpoint and list the remote segments still to fetch.",
        assumption: "A fork fetches nothing until the caller resolves it. Segment walking follows the remote index order.",
        example: "Plan replica catch-up after a partition heals.",
        requires: &["storage.checkpoint_negotiation@0.1.0", "storage.segment_index@0.1.0"],
        aliases: &["sync planner", "checkpoint sync", "fetch plan"],
    }
}
