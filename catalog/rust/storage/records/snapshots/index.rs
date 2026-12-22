modules! {
    "storage.publish_bytes@0.1.0" => "publish_bytes.rs" {
        binding: stringify!(use app_components::publish_bytes::publish_bytes;),
        interface: "publish_bytes(path: &Path, staging: &Path, bytes: &[u8]) -> io::Result<()>",
        name: "Atomic file replacement",
        purpose: "Write and sync caller-encoded bytes to a new sibling file before renaming it over the original.",
        assumption: "One writer, trusted directory, distinct sibling paths and atomic rename support. Caller handles leftover staging files and directory sync.",
        example: "Publish a serialized application ledger without truncating the last good copy.",
        requires: &[],
        aliases: &["atomic write", "save JSON file", "safe file update", "staged write"],
    }
    "storage.snapshot_codec@0.1.0" => "snapshot_codec.rs" {
        binding: stringify!(use app_components::snapshot_codec::encode_snapshot;),
        interface: "encode_snapshot(snapshot: &RecordSnapshot, max_payload: NonZeroU32) -> io::Result<Vec<u8>>; decode_snapshot(payload: &[u8]) -> io::Result<RecordSnapshot>",
        name: "Complete record snapshot codec",
        purpose: "Serialize revision and complete ordered records; reject malformed fields, duplicate and unordered keys.",
        assumption: "Payload is bounded by caller when decoding; snapshot revision is caller-validated.",
        example: "Serialize a checkpoint containing the current byte records.",
        requires: &[],
        aliases: &[
            "snapshot format",
            "checkpoint serialization",
            "encode local records",
            "snapshot validation",
            "save and load dataset bytes",
            "binary record serialization",
        ],
    }
    "storage.snapshot_diff@0.1.0" => "snapshot_diff.rs" {
        binding: stringify!(use app_components::snapshot_diff::snapshot_diff;),
        interface: "snapshot_diff(before: &BTreeMap<Vec<u8>, Vec<u8>>, after: &BTreeMap<Vec<u8>, Vec<u8>>) -> Vec<Mutation>",
        name: "Record snapshot difference",
        purpose: "Generate deterministic puts and deletes transforming a complete before map into an after map.",
        assumption: "Inputs are complete materialized snapshots. Changes are ordered by key.",
        example: "Construct a compact batch for saving an edited snapshot.",
        requires: &["storage.mutation@0.1.0"],
        aliases: &[
            "snapshot delta",
            "record diff",
            "map changes",
            "sync differences",
        ],
    }
    "storage.snapshot_file@0.1.1" => "snapshot_file.rs" {
        binding: stringify!(use app_components::snapshot_file::publish_snapshot;),
        interface: "publish_snapshot(path: &Path, staging: &Path, snapshot: &RecordSnapshot, max_payload: NonZeroU32) -> io::Result<()>; load_snapshot(path: &Path, max_payload: NonZeroU32) -> io::Result<RecordSnapshot>",
        name: "Staged snapshot file publication",
        purpose: "Write and synchronize a framed snapshot to an exclusive staging file before rename; strictly load a single frame.",
        assumption: "Trusted directory, exclusive writer, distinct sibling paths and atomic rename support. Directory sync is external; failed publication may leave staging data.",
        example: "Replace a checkpoint file by writing a distinct sibling staging path.",
        requires: &["storage.publish_bytes@0.1.0", "storage.read_record_frame@0.1.0", "storage.record_frame@0.1.0", "storage.snapshot_codec@0.1.0"],
        aliases: &[
            "checkpoint file",
            "snapshot save",
            "load persisted records",
            "persist records",
            "recoverable ledger file",
        ],
    }
    "storage.snapshot_retention@0.1.0" => "snapshot_retention.rs" {
        binding: stringify!(use app_components::snapshot_retention::snapshots_to_delete;),
        interface: "snapshots_to_delete(snapshots, keep_newest, period_ticks, keep_periods) -> Vec<I>",
        name: "Snapshot retention selection",
        purpose: "Select snapshots to delete under newest-plus-periodic retention.",
        assumption: "Input may be unsorted. Period buckets are computed after keeping the newest; zero period disables periodic keeping.",
        example: "Keep three newest snapshots plus one per day for a week.",
        requires: &[],
        aliases: &["snapshot retention", "snapshots to delete", "periodic snapshot keeping", "snapshot pruning"],
    }
    "storage.snapshot_catalog@0.1.0" => "snapshot_catalog.rs" {
        binding: stringify!(use app_components::snapshot_catalog::SnapshotCatalog;),
        interface: "SnapshotCatalog::add(entry), latest(), at_or_before(tick), remove(&id), total_bytes(), entries()",
        name: "Snapshot catalog",
        purpose: "Track snapshot metadata and pick the newest snapshot at or before a tick.",
        assumption: "Ties on tick go to the later-added entry. Duplicate ids are returned to the caller.",
        example: "Choose the restore point for a point-in-time recovery.",
        requires: &[],
        aliases: &["snapshot catalog", "snapshot registry", "restore point selection"],
    }
    "storage.atomic_snapshot_store@0.1.0" => "atomic_snapshot_store.rs" {
        binding: stringify!(use app_components::atomic_snapshot_store::AtomicSnapshotStore;),
        interface: "AtomicSnapshotStore::new(dir), save(name, bytes), load(name) -> io::Result<Option<Vec<u8>>>, list()",
        name: "Atomic snapshot file store",
        purpose: "Save and load named snapshots in one directory with atomic publication.",
        assumption: "Names must be plain file names. Listing covers committed snapshots only.",
        example: "Persist restore points beside the data they capture.",
        requires: &["storage.publish_bytes@0.1.0"],
        aliases: &["snapshot store", "atomic snapshot save", "snapshot files"],
    }
    "storage.incremental_snapshot@0.1.0" => "incremental_snapshot.rs" {
        binding: stringify!(use app_components::incremental_snapshot::IncrementalSnapshotChain;),
        interface: "IncrementalSnapshotChain::new(base), add_snapshot(next) -> usize, materialize(), snapshot_at(step), squash(), delta_count()",
        name: "Incremental snapshot chain",
        purpose: "Store a base snapshot plus per-step deltas and materialize any step on demand.",
        assumption: "Adding a snapshot diffs against the materialized state, costing a full pass per step.",
        example: "Keep many restore points without storing every full copy.",
        requires: &[],
        aliases: &["incremental snapshot", "delta chain", "snapshot chain"],
    }
}
