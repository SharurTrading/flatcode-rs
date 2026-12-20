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
}
