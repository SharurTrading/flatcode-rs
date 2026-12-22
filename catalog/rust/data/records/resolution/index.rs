modules! {
    "data.last_revision@0.1.0" => "last_revision.rs" {
        binding: stringify!(use app_components::last_revision::last_revision;),
        interface: "last_revision(items: &[T], key, revision) -> BTreeMap<K, &T>",
        name: "Latest record with last write wins",
        purpose: "Keep the highest revision per ID and prefer the last occurrence on a tie.",
        assumption: "Key and revision run once per input in order. Output is sorted by key.",
        example: "last_revision(&rows, key, revision)",
        requires: &["data.latest_by_key@0.1.0"],
        aliases: &["later occurrence wins", "last wins revision ties", "equal revisions", "latest update by key"],
    }
    "data.latest_ranked_slice@0.1.0" => "latest_ranked_slice.rs" {
        binding: stringify!(use app_components::latest_ranked_slice::latest_ranked_slice;),
        interface: "latest_ranked_slice(items: &[T], key, revision, keep, rank, offset: usize, limit: usize) -> Result<RankedPage { rows: Vec<&T>, total: usize }, OffsetOverflow>",
        name: "Rank latest records by offset and limit",
        purpose: "Resolve highest revision per key, filter once, rank descending and paginate with total.",
        assumption: "Last wins revision ties. Equal ranks use ascending key. Zero limit counts all matches. Overflow fails before callbacks.",
        example: "latest_ranked_slice(&rows, id, revision, include, score, offset, limit)",
        requires: &["data.last_revision@0.1.0", "data.offset_window@0.1.0", "data.ranked_offset@0.1.0", "data.ranked_page@0.1.0"],
        aliases: &["last wins revision ties", "arbitrary offset", "later occurrence wins", "eligibility after selection"],
    }
    "data.revision_as_of@0.1.0" => "revision_as_of.rs" {
        binding: stringify!(use app_components::revision_as_of::revision_as_of;),
        interface: "revision_as_of(rows: &[T], key, revision, cutoff: &R) -> BTreeMap<K, &T>",
        name: "Point in time record snapshot",
        purpose: "Recover the most recent revision per key at or before a cutoff.",
        assumption: "Compare revisions using the caller order and prefer later occurrences on ties. Exclude future records entirely.",
        example: "revision_as_of(&events, id, timestamp, cutoff)",
        requires: &[],
        aliases: &["as of snapshot", "time travel", "latest before cutoff"],
    }
    "data.conflicting_revisions@0.1.0" => "conflicting_revisions.rs" {
        binding: stringify!(use app_components::conflicting_revisions::conflicting_revisions;),
        interface: "conflicting_revisions(items: &[T], key, revision, payload) -> BTreeMap<(K, R), Vec<usize>>",
        name: "Divergent equal revisions",
        purpose: "Find repeated key and revision pairs whose payloads differ and return all affected positions.",
        assumption: "Positions are zero based. The caller defines payload equality. Harmless replays produce no conflict.",
        example: "conflicting_revisions(&events, identity, revision, payload)",
        requires: &[],
        aliases: &["payload divergence", "conflicting duplicate versions", "replay mismatch"],
    }
    "data.latest_consensus@0.1.0" => "latest_consensus.rs" {
        binding: stringify!(use app_components::latest_consensus::latest_consensus;),
        interface: "latest_consensus(items: &[T], key, revision, payload) -> (BTreeMap<K, &T>, BTreeSet<K>)",
        name: "Latest records with conflict quarantine",
        purpose: "Return the first highest-revision record per key when all payloads at that revision agree, and a set of disputed keys otherwise.",
        assumption: "Projections must be stable. Identical replays are accepted and older conflicts are ignored. Both collections are ordered by key.",
        example: "let (current, disputed) = latest_consensus(&rows, id, revision, payload);",
        requires: &["data.latest_by_key@0.1.0", "data.conflicting_revisions@0.1.0"],
        aliases: &["conflict-free latest records", "conflicting latest revision", "quarantine disputed keys", "revision replay consensus"],
    }
    "data.revision_history@0.1.0" => "revision_history.rs" {
        binding: stringify!(use app_components::revision_history::revision_history;),
        interface: "revision_history(rows: &[T], key, revision, limit: usize) -> BTreeMap<K, Vec<&T>>",
        name: "Bounded history per record",
        purpose: "Retain the newest distinct revisions per key and list them newest first.",
        assumption: "For equal revisions retain the last occurrence. A zero limit returns no groups.",
        example: "revision_history(&rows, key, revision, depth)",
        requires: &[],
        aliases: &["audit trail", "retain recent versions", "record history"],
    }
    "data.optimistic_patch@0.1.0" => "optimistic_patch.rs" {
        binding: stringify!(use app_components::optimistic_patch::apply_optimistic_patch;),
        interface: "apply_optimistic_patch(store, key: &K, expected_revision, next_value) -> Result<(u64, V), PatchError<V>>",
        name: "Optimistic revision-guarded patch",
        purpose: "Update a versioned entry only when its stored revision matches, returning rejected values intact on conflict.",
        assumption: "Revisions advance by one with checked u64 arithmetic. Store stays unchanged on every error.",
        example: "apply_optimistic_patch(&mut store, &1, 2, next)",
        requires: &[],
        aliases: &["compare and swap", "optimistic concurrency", "etag patch", "stale revision"],
    }
    "data.delta_changelog@0.1.0" => "delta_changelog.rs" {
        binding: stringify!(use app_components::delta_changelog::build_changelog;),
        interface: "build_changelog(events: &[(K, u64, Option<V>)]) -> Result<Vec<ChangeEvent<&K, &V>>, ChangelogOrderError>",
        name: "Minimal revision changelog",
        purpose: "Emit Inserted, Updated and Deleted events from monotonic snapshots without cloning keys while suppressing no-op updates and redundant deletes.",
        assumption: "Revisions per key must strictly increase. None marks a deletion tombstone.",
        example: "build_changelog(&events)",
        requires: &[],
        aliases: &["change data capture", "delta log", "diff history", "tombstone changelog"],
    }
    "data.canonical_dedup_report@0.1.0" => "canonical_dedup_report.rs" {
        binding: stringify!(use app_components::canonical_dedup_report::canonical_dedup_report;),
        interface: "canonical_dedup_report(rows, canonical_key, payload) -> DedupReport { canonical, conflicts }",
        name: "Canonical deduplication with provenance",
        purpose: "Merge identical records sharing a normalized key with absorbed row positions and quarantine disagreeing payloads.",
        assumption: "First row represents each clean canonical group. Caller defines normalization and payload equality.",
        example: "canonical_dedup_report(&rows, norm_key, payload)",
        requires: &[],
        aliases: &["entity deduplication", "merge provenance", "normalized duplicates"],
    }
    "data.field_level_patch_merge@0.1.0" => "field_level_patch_merge.rs" {
        binding: stringify!(use app_components::field_level_patch_merge::merge_field_patches;),
        interface: "merge_field_patches(base: &BTreeMap<K, V>, local: &BTreeMap<K, Option<V>>, remote: &BTreeMap<K, Option<V>>) -> FieldPatchMerge<'_, K, V>",
        name: "Sparse field-level patch merge",
        purpose: "Merge two sparse field patches with explicit touch and untouch semantics, keeping untouched fields omitted and surfacing divergent touches with base/local/remote.",
        assumption: "Absent keys are untouched, Some sets and None clears. Divergent explicit touches conflict even when one matches base.",
        example: "merge_field_patches(&base, &local_patch, &remote_patch)",
        requires: &[],
        aliases: &["field level merge", "sparse patch merge", "touch untouch merge", "partial update conflict"],
    }
    "data.conflict_resolution_ledger@0.1.0" => "conflict_resolution_ledger.rs" {
        binding: stringify!(use app_components::conflict_resolution_ledger::ConflictLedger;),
        interface: "ConflictLedger::new(ids) · record(id, Resolution), clear_decision(&id), unresolved(), unresolved_count(), finalize()",
        name: "Conflict resolution decision ledger",
        purpose: "Track KeepLocal, KeepRemote, and Custom decisions across a fixed conflict ID set, rejecting unknown IDs intact and finalizing only when all are resolved.",
        assumption: "Conflict IDs are deduplicated and immutable after construction. Finalize returns the ledger intact on missing decisions.",
        example: "ConflictLedger::new([\"title\", \"owner\"])",
        requires: &[],
        aliases: &["conflict ledger", "merge decision tracker", "resolve all conflicts", "resolution checklist"],
    }
}
