modules! {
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
    "storage.snapshot_file@0.1.0" => "snapshot_file.rs" {
        binding: stringify!(use app_components::snapshot_file::publish_snapshot;),
        interface: "publish_snapshot(path: &Path, staging: &Path, snapshot: &RecordSnapshot, max_payload: NonZeroU32) -> io::Result<()>; load_snapshot(path: &Path, max_payload: NonZeroU32) -> io::Result<RecordSnapshot>",
        name: "Staged snapshot file publication",
        purpose: "Write and synchronize a framed snapshot to an exclusive staging file before rename; strictly load a single frame.",
        assumption: "Trusted directory, exclusive writer, distinct sibling paths and atomic rename support. Directory sync is external; failed publication may leave staging data.",
        example: "Replace a checkpoint file by writing a distinct sibling staging path.",
        requires: &["storage.read_record_frame@0.1.0", "storage.record_frame@0.1.0", "storage.snapshot_codec@0.1.0"],
        aliases: &[
            "atomic file replacement",
            "checkpoint file",
            "snapshot save",
            "staged write",
            "load persisted records",
        ],
    }
}
