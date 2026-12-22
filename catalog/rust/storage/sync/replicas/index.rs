modules! {
    "storage.merge_record_sets@0.1.0" => "merge_record_sets.rs" {
        binding: stringify!(use app_components::merge_record_sets::merge_record_sets;),
        interface: "merge_record_sets(base: &BTreeMap<K,T>, local: &BTreeMap<K,T>, remote: &BTreeMap<K,T>) -> RecordMerge<K,T>",
        name: "Three-way snapshot reconciliation",
        purpose: "Merge all keys against a common base; separate resolved records from conflicting key edits.",
        assumption: "Maps are complete snapshots sharing the same base. Conflicts require an explicit caller decision.",
        example: "Reconcile an edited offline document map before upload.",
        requires: &["storage.three_way_merge@0.1.0"],
        aliases: &[
            "merge snapshots",
            "record conflicts",
            "offline reconciliation",
            "map three way merge",
        ],
    }
    "storage.replica_map@0.1.0" => "replica_map.rs" {
        binding: stringify!(use app_components::replica_map::ReplicaMap;),
        interface: "ReplicaMap<K,A,T>::default(); assign(key, actor, value), merge(other), versions(key)",
        name: "Offline causal record map",
        purpose: "Merge records independently while retaining concurrent edits and deletes; reject divergent equal-version values atomically.",
        assumption: "Actor identities have continuous nonforking histories per key. Share complete versions, including deleted keys.",
        example: "Merge a local and remote replica map after reconnecting.",
        requires: &["storage.replica_register@0.1.0"],
        aliases: &[
            "replicated map",
            "offline first",
            "crdt map",
            "causal synchronization",
            "merge replicas",
        ],
    }
    "storage.replica_register@0.1.0" => "replica_register.rs" {
        binding: stringify!(use app_components::replica_register::ReplicaRegister;),
        interface: "ReplicaRegister<A,T>::default(); assign(actor: &A, value: Option<T>), merge(other: &Self), entries() -> &[RegisterEntry<A,T>]",
        name: "Multi-value causal register",
        purpose: "Merge causal histories, discarding dominated writes and retaining concurrent values and tombstones.",
        assumption: "Stable nonforking actor identities for each register; retain tombstones. Entry order unspecified.",
        example: "Merge concurrent offline edits and surface all unresolved versions.",
        requires: &["storage.version_vector@0.1.0"],
        aliases: &[
            "multi value register",
            "crdt register",
            "causal conflict",
            "concurrent delete",
            "offline conflict",
        ],
    }
    "storage.three_way_merge@0.1.0" => "three_way_merge.rs" {
        binding: stringify!(use app_components::three_way_merge::three_way_merge;),
        interface: "three_way_merge(base: &T, local: T, remote: T) -> ThreeWayMerge<T>",
        name: "Three-way value merge",
        purpose: "Resolve independent or identical changes relative to a shared base; surface simultaneous incompatible edits.",
        assumption: "Base must be the common ancestor. Optional values represent absence and deletion.",
        example: "Merge a locally and remotely edited field relative to its last synced value.",
        requires: &[],
        aliases: &[
            "three way conflict",
            "common ancestor",
            "resolve edits",
            "offline rebase",
        ],
    }
    "storage.version_vector@0.1.0" => "version_vector.rs" {
        binding: stringify!(use app_components::version_vector::VersionVector;),
        interface: "VersionVector<A>::default(); counter(actor), observe(actor, counter), advance(actor), join(other), compare(other) -> CausalOrder",
        name: "Replica version vector",
        purpose: "Track per-actor monotone counters and compare causal histories, including concurrency.",
        assumption: "Actor identities have stable ordering and unique continuous histories. Missing counters mean zero.",
        example: "Detect concurrent offline edits before attempting a merge.",
        requires: &[],
        aliases: &[
            "causal clock",
            "vector clock",
            "causal histories",
            "replica version",
            "concurrent edits",
        ],
    }
    "storage.grow_only_set@0.1.0" => "grow_only_set.rs" {
        binding: stringify!(use app_components::grow_only_set::GrowOnlySet;),
        interface: "GrowOnlySet::new(), insert(value) -> bool, merge(&other) -> usize, contains(&value), is_subset_of(&other)",
        name: "Grow-only set CRDT",
        purpose: "A set replicas converge on by union, reporting how many elements a merge added.",
        assumption: "Elements are never removed. Merge is set union: commutative and idempotent.",
        example: "Merge seen message ids from two replicas.",
        requires: &[],
        aliases: &["g-set", "grow only set", "crdt set"],
    }
    "storage.pn_counter@0.1.0" => "pn_counter.rs" {
        binding: stringify!(use app_components::pn_counter::PnCounter;),
        interface: "PnCounter::new(), increment(node, by), decrement(node, by), value() -> i128, merge(&other)",
        name: "PN-Counter CRDT",
        purpose: "Count up and down across replicas with per-node tallies merged by maximum.",
        assumption: "Each node only increases its own tallies. Zero amounts create no entry.",
        example: "Track a replicated balance that converges after a partition.",
        requires: &[],
        aliases: &["pn counter", "crdt counter", "replicated counter"],
    }
    "storage.observed_remove_set@0.1.0" => "observed_remove_set.rs" {
        binding: stringify!(use app_components::observed_remove_set::ObservedRemoveSet;),
        interface: "ObservedRemoveSet::new(), add(value, node, counter) -> bool, remove(&value) -> usize, contains(&value), merge(&other)",
        name: "Observed-remove set CRDT",
        purpose: "Remove only the add tags already observed, so concurrent adds survive merges.",
        assumption: "The caller supplies a fresh tag per add, strictly increasing per node. Tombstones are retained.",
        example: "Merge a shared tag set across offline replicas.",
        requires: &[],
        aliases: &["or-set", "observed remove set", "crdt set"],
    }
    "storage.lww_map@0.1.0" => "lww_map.rs" {
        binding: stringify!(use app_components::lww_map::LwwMap;),
        interface: "LwwMap::new(), put(key, value, timestamp, node) -> bool, remove(key, timestamp, node), get(&key), merge(&other)",
        name: "Last-writer-wins map CRDT",
        purpose: "Resolve each key by its highest timestamp and node stamp, tombstones included.",
        assumption: "Stamps must be unique per node; an exact stamp collision keeps the first writer.",
        example: "Merge key-value edits from offline replicas.",
        requires: &[],
        aliases: &["lww map", "last writer wins map", "crdt map"],
    }
    "storage.or_map@0.1.0" => "or_map.rs" {
        binding: stringify!(use app_components::or_map::OrMap;),
        interface: "OrMap::new(), put(key, value, node, counter) -> bool, remove_key(&key), get(&key), get_deterministic(&key), merge(&other)",
        name: "Observed-remove map CRDT",
        purpose: "Keep concurrently written values per key until an observed remove retires their tags.",
        assumption: "Tags are globally unique by caller contract. Concurrent puts surface as multiple live values.",
        example: "Merge a replicated map without losing concurrent writes.",
        requires: &[],
        aliases: &["or-map", "observed remove map", "multi-value map"],
    }
}
