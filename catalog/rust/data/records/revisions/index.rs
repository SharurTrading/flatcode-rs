modules! {
    "data.current_ranked_page@0.1.0" => "current_ranked_page.rs" {
        binding: stringify!(use app_components::current_ranked_page::current_ranked_page;),
        interface: "current_ranked_page(items: &[T], key, revision, keep, rank, page_index: usize, page_size: NonZeroUsize) -> RankedPage { rows: Vec<&T>, total: usize }",
        name: "Rank and page latest records",
        purpose: "Select the latest revision per key, filter, rank descending and paginate with a matched total.",
        assumption: "Callbacks take &T. First wins highest revision ties. Pass only the score as rank for ascending key ties across pages. Zero-based, empty past end.",
        example: "current_ranked_page(&rows, |r| r.id, |r| r.rev, |r| r.active, |r| r.score, index, size)",
        requires: &["data.current_records@0.1.0", "data.ranked_page@0.1.0"],
        aliases: &[
            "leaderboard",
            "latest per id",
            "versioned records",
            "score ranking",
            "top results",
            "pagination",
            "deduplicate sort paginate",
            "current revisions",
            "highest score",
        ],
    }
    "data.current_records@0.1.0" => "current_records.rs" {
        binding: stringify!(use app_components::current_records::current_records;),
        interface: "current_records(items: &[T], key, revision, keep) -> Vec<&T>",
        name: "Filter latest records",
        purpose: "Select the highest revision per key before applying a caller predicate.",
        assumption: "Each callback takes &T. First wins revision ties. Output is in ascending key order.",
        example: "Hide deleted records without restoring an older version.",
        requires: &["data.latest_by_key@0.1.0"],
        aliases: &[
            "deduplicate",
            "current state",
            "latest visible",
            "tombstone",
            "active revisions",
        ],
    }
    "data.latest_by_key@0.1.0" => "latest_by_key.rs" {
        binding: stringify!(use app_components::latest_by_key::latest_by_key;),
        interface: "latest_by_key<'a, T, K: Ord, R: Ord>(items: &'a [T], key: impl FnMut(&'a T) -> K, revision: impl FnMut(&'a T) -> R) -> BTreeMap<K, &'a T>",
        name: "Latest record per key",
        purpose: "Select the highest revision of each key. Keep the first record on ties, sorted by key.",
        assumption: "Keys and revisions must have consistent order. Apply any status filter after resolving versions.",
        example: "Build a current inventory from out-of-order stock updates.",
        requires: &[],
        aliases: &[
            "latest per group",
            "newest by id",
            "deduplicate by key",
            "greatest revision",
            "last version",
            "most recent events",
            "latest state per device",
        ],
    }
    "data.current_top_by_group@0.1.0" => "current_top_by_group.rs" {
        binding: stringify!(use app_components::current_top_by_group::current_top_by_group;),
        interface: "current_top_by_group(items: &[T], k: usize, key, revision, keep, group, rank) -> BTreeMap<G, Vec<&T>>",
        name: "Top current records per group",
        purpose: "Resolve the latest revision per key, filter current records, then select the highest ranks per group.",
        assumption: "Callbacks take &T. First wins revision ties. Groups ascend. Rank by score alone for ascending key ties. Zero k gives an empty map.",
        example: "current_top_by_group(&rows, k, |r| r.id, |r| r.rev, |r| r.active, |r| r.group, |r| r.score)",
        requires: &["data.current_records@0.1.0", "data.top_k_by_group@0.1.0"],
        aliases: &[
            "latest revision top scores per group",
            "versioned leaderboard",
            "newest snapshot per group",
            "team ranking after revisions",
            "rank latest records by category",
            "grouped top k after deduplication",
            "highest revision per id",
        ],
    }
}
