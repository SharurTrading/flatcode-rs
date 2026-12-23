modules! {
    "storage.read_set_validation@0.1.0" => "read_set_validation.rs" {
        binding: stringify!(use app_components::read_set_validation::read_set_validation;),
        interface: "read_set_validation(current: &BTreeMap<K,u64>, reads: &BTreeMap<K,Option<u64>>) -> Option<&K>",
        name: "Optimistic transaction read validation",
        purpose: "Check each observed key revision including expected absences before committing.",
        assumption: "Caller holds a stable revision snapshot during validation and commit; key revisions never repeat after updates.",
        example: "Identify the first observed key changed by a concurrent transaction.",
        requires: &[],
        aliases: &["optimistic concurrency control", "transaction read set"],
    }
    "storage.unique_claims@0.1.0" => "unique_claims.rs" {
        binding: stringify!(use app_components::unique_claims::UniqueClaims;),
        interface: "UniqueClaims<K,O>::new(), replace(&owner, claims), owner(&key)",
        name: "Unique secondary key ownership",
        purpose: "Atomically update ownership claims while forbidding collisions and allowing one owner multiple claims.",
        assumption: "Caller serializes access; claim replacement is a complete set for one owner.",
        example: "Enforce unique names or alternate identifiers across records.",
        requires: &[],
        aliases: &["unique index", "unique alias ownership"],
    }
    "storage.record_rename@0.1.0" => "record_rename.rs" {
        binding: stringify!(use app_components::record_rename::record_rename;),
        interface: "record_rename(records: &mut BTreeMap<K,V>, old: &K, new: K) -> Result<(), RenameError<K>>",
        name: "Collision-safe record rename",
        purpose: "Move an owned record to another key without silently overwriting existing data.",
        assumption: "Exclusive mutable access; keys compare exactly under their ordering.",
        example: "Rename a record whose identity is stored as a map key.",
        requires: &[],
        aliases: &["rename key", "move record"],
    }
    "storage.atomic_adjustments@0.1.0" => "atomic_adjustments.rs" {
        binding: stringify!(use app_components::atomic_adjustments::atomic_adjustments;),
        interface: "atomic_adjustments(records: &mut BTreeMap<K,u64>, changes: &[(K,i64)]) -> Result<(),AdjustmentError>",
        name: "Atomic multi-record balance adjustments",
        purpose: "Validate all cumulative changes against numeric bounds before applying any account adjustment.",
        assumption: "All accounts exist; signed i64 adjustments are applied in input order, balances are unsigned. Exclusive access.",
        example: "Apply transfers and inventory adjustments without partial mutation.",
        requires: &[],
        aliases: &["atomic increments", "balance transaction"],
    }
    "storage.keyed_write_set@0.1.0" => "keyed_write_set.rs" {
        binding: stringify!(use app_components::keyed_write_set::KeyedWriteSet;),
        interface: "KeyedWriteSet<K,V>::new(), stage(key, Option<V>), merge(other), into_changes()",
        name: "Disjoint transaction write-set merge",
        purpose: "Combine staged writes from disjoint transactions and retain the rejected write set when keys overlap.",
        assumption: "Keys are exact ordered identities; None represents deletion and conflicts just like a write.",
        example: "Merge independent batch updates before application.",
        requires: &[],
        aliases: &["write set conflict", "merge transactions"],
    }
    "storage.indexed_record_store@0.1.0" => "indexed_record_store.rs" {
        binding: stringify!(use app_components::indexed_record_store::IndexedRecordStore;),
        interface: "IndexedRecordStore<K,A,V>::new(), put(key,value,aliases), get_by_alias(&alias), remove(&key)",
        name: "In-memory records with unique aliases",
        purpose: "Compose unique secondary key claims with record storage so collision rejection leaves old values and lookups intact.",
        assumption: "Single mutable owner; alias sets are complete on each replacement; caller owns persistence.",
        example: "Maintain a collection of records addressable by unique alternate names.",
        requires: &["storage.unique_claims@0.1.0"],
        aliases: &["indexed record collection", "unique secondary lookup"],
    }
    "storage.versioned_scan@0.1.0" => "versioned_scan.rs" {
        binding: stringify!(use app_components::versioned_scan::versioned_scan;),
        interface: "versioned_scan(records, revision, after: Option<(u64,&K)>, limit: NonZeroUsize) -> Option<Vec<(&K,&V)>>",
        name: "Revision-bound keyset scan",
        purpose: "Read pages from an ordered map and reject continuation from a changed snapshot revision.",
        assumption: "Caller supplies immutable snapshot identity; each page carries same revision and last key.",
        example: "Resume a stable snapshot scan without skipping or repeating the cursor item.",
        requires: &[],
        aliases: &["snapshot pagination", "revision cursor"],
    }
    "storage.transaction_lock_order@0.1.0" => "transaction_lock_order.rs" {
        binding: stringify!(use app_components::transaction_lock_order::transaction_lock_order;),
        interface: "transaction_lock_order(requests: &[(K,bool)]) -> BTreeMap<&K,bool>",
        name: "Canonical transaction key acquisition plan",
        purpose: "Normalize requested lock keys, promoting shared requests to exclusive when both occur.",
        assumption: "All transactions acquiring overlapping record locks must follow the same ordered key plan. No lock implementation.",
        example: "Plan ordered record acquisitions, with true denoting exclusive access.",
        requires: &[],
        aliases: &["canonical lock ordering", "transaction lock escalation"],
    }
    "storage.conditional_write_plan@0.1.0" => "conditional_write_plan.rs" {
        binding: stringify!(use app_components::conditional_write_plan::conditional_write_plan;),
        interface: "conditional_write_plan(current,reads,writes) -> Result<BTreeMap<K,Option<V>>, (WritePlanError,BTreeMap<K,Option<V>>)>",
        name: "Validated optimistic write plan",
        purpose: "Compose read-set validation with checks that every staged write was conditioned on a prior observation.",
        assumption: "Caller validates and applies under one stable snapshot lock; absence observations assert current absence, not historical nonexistence.",
        example: "Reject blind writes and stale observed revisions before persisting a staged transaction.",
        requires: &["storage.read_set_validation@0.1.0"],
        aliases: &["conditional write planning", "optimistic read write validation"],
    }
    "storage.optimistic_update@0.1.0" => "optimistic_update.rs" {
        binding: stringify!(use app_components::optimistic_update::OptimisticUpdater;),
        interface: "OptimisticUpdater::new(max_attempts), run(read, update, swap) -> Result<UpdateOutcome<T>, OptimisticError<E>>",
        name: "Optimistic compare-and-swap update",
        purpose: "Retry a read-modify-swap update until it wins or attempts run out.",
        assumption: "Each retry re-reads. Read and swap errors abort immediately; the swap closure must compare the version it was given.",
        example: "Update a versioned record without holding a lock across the read.",
        requires: &[],
        aliases: &["optimistic update", "compare and swap retry", "cas loop", "optimistic concurrency"],
    }
    "storage.sparse_transaction@0.1.0" => "sparse_transaction.rs" {
        binding: stringify!(use app_components::sparse_transaction::SparseTransaction;),
        interface: "SparseTransaction::new(&mut records), get(&key), edit(key), edit_or_insert_with(key, initial), put(key, value), commit()",
        name: "Sparse transaction for a hash map",
        purpose: "Stage inserts and edits, copy only touched values and discard pending writes on early return.",
        assumption: "Exclusive writer and independent value clones. No rollback of external effects or panics during commit.",
        example: "Reserve stock at two depots and commit after both checks pass.",
        requires: &[],
        aliases: &["sparse transaction", "copy on write transaction", "staged record edits", "rollback partial updates"],
    }
    "storage.transactional_map@0.1.0" => "transactional_map.rs" {
        binding: stringify!(use app_components::transactional_map::TransactionalMap;),
        interface: "TransactionalMap::new(), begin(), commit(), rollback(), insert(key, value), get(&key), in_transaction()",
        name: "Single-level transactional map",
        purpose: "Stage map writes in a cloned working copy and commit or discard them atomically.",
        assumption: "Beginning clones the committed map, suiting small maps. Outside a transaction, writes apply directly.",
        example: "Stage a batch of record edits and roll them all back on a validation failure.",
        requires: &[],
        aliases: &["transactional map", "staged writes", "rollback map"],
    }
    "storage.savepoint_stack@0.1.0" => "savepoint_stack.rs" {
        binding: stringify!(use app_components::savepoint_stack::SavepointMap;),
        interface: "SavepointMap::new(), begin(), savepoint(), rollback_to_savepoint(), release_savepoint(), commit(), depth()",
        name: "Savepoint-stack transactional map",
        purpose: "Nest savepoints inside one map transaction and roll back or release them independently.",
        assumption: "Each snapshot clones the map. Commit requires depth exactly one; release keeps the top state.",
        example: "Try an optional sub-batch inside a transaction and roll back only that savepoint.",
        requires: &[],
        aliases: &["savepoints", "nested transaction map", "savepoint stack"],
    }
    "storage.repository@0.1.0" => "repository.rs" {
        binding: stringify!(use app_components::repository::Repository;),
        interface: "Repository::new(feed_capacity), insert(key, value), remove(&key), get(&key), begin(), commit(), rollback(), changes()",
        name: "Transactional repository with change feed",
        purpose: "Stage record writes in a transaction and publish committed changes to a feed in call order.",
        assumption: "Staged changes are not coalesced and publish only on commit. Beginning clones the committed map.",
        example: "Publish record edits only when their transaction commits.",
        requires: &["storage.transactional_map@0.1.0", "backend.change_feed@0.1.0"],
        aliases: &["transactional repository", "change publishing repository", "record change feed"],
    }
    "storage.secondary_index@0.1.0" => "secondary_index.rs" {
        binding: stringify!(use app_components::secondary_index::SecondaryIndex;),
        interface: "SecondaryIndex::new(), insert(primary, index_key) -> Option<I>, remove(&primary), lookup(&index_key) -> Vec<&K>",
        name: "Non-unique secondary index",
        purpose: "Group primaries under index keys, moving a primary cleanly when its index key changes.",
        assumption: "Each primary carries exactly one index key. Lookup order is unspecified.",
        example: "Find all records sharing a status.",
        requires: &[],
        aliases: &["secondary index", "nonunique index", "index key lookup"],
    }
    "storage.memtable@0.1.0" => "memtable.rs" {
        binding: stringify!(use app_components::memtable::Memtable;),
        interface: "Memtable::new(), put(key, value, entry_bytes), delete(key, entry_bytes), get(&key), scan(range), freeze(), should_flush(limit)",
        name: "Sorted memtable",
        purpose: "Buffer sorted puts and tombstoned deletes with a byte estimate for flush decisions.",
        assumption: "Estimated bytes count only the latest entry per key, using caller-supplied entry sizes.",
        example: "Buffer writes before flushing a sorted run.",
        requires: &[],
        aliases: &["memtable", "lsm write buffer", "tombstone table"],
    }
    "storage.aggregate_repository@0.1.0" => "aggregate_repository.rs" {
        binding: stringify!(use app_components::aggregate_repository::AggregateRepository;),
        interface: "AggregateRepository::new(snapshot_every_events), load(id, initial, evolve) -> LoadedAggregate, save(id, loaded) -> Result<u64, SaveError<E>>",
        name: "Snapshotting aggregate repository",
        purpose: "Load aggregates from snapshots plus event tails and save pending events at the exact loaded version.",
        assumption: "A version conflict restores the pending events to the aggregate. Snapshots live in memory with the repository.",
        example: "Persist event-sourced orders without replaying full history.",
        requires: &["storage.event_store@0.1.0", "backend.event_sourced_aggregate@0.1.0", "storage.snapshot_trigger@0.1.0"],
        aliases: &["aggregate repository", "event sourced repository", "snapshot loading"],
    }
    "storage.lsm_store@0.1.0" => "lsm_store.rs" {
        binding: stringify!(use app_components::lsm_store::LsmStore;),
        interface: "LsmStore::new(hash_of, bloom_bits, bloom_hashes), put(key, value, bytes), delete(key, bytes), get(&key), flush(), compact(), run_count()",
        name: "LSM-lite store",
        purpose: "Buffer writes in a memtable, flush sorted runs behind bloom filters, and merge runs on compaction.",
        assumption: "Compaction merges flushed runs only; the memtable keeps shadowing them until the next flush.",
        example: "Prototype a log-structured key-value store in memory.",
        requires: &["storage.memtable@0.1.0", "storage.bloom_filter@0.1.0"],
        aliases: &["lsm store", "log structured merge", "sorted runs"],
    }
    "storage.durable_repository@0.1.0" => "durable_repository.rs" {
        binding: stringify!(use app_components::durable_repository::DurableRepository;),
        interface: "DurableRepository::open(path, max_payload, feed_capacity, encode, decode), insert(key, value), remove(&key), get(&key), begin(), commit(), rollback()",
        name: "Journal-backed repository",
        purpose: "Replay a durable journal into a transactional repository and journal every committed change.",
        assumption: "A journal write error leaves memory ahead of disk; reopening restores journal truth. Recovery replays into the change feed.",
        example: "Persist records with an auditable change journal.",
        requires: &["storage.repository@0.1.0", "storage.durable_journal@0.1.0"],
        aliases: &["durable repository", "journal repository", "persistent records"],
    }
    "storage.mvcc_store@0.1.0" => "mvcc_store.rs" {
        binding: stringify!(use app_components::mvcc_store::MvccStore;),
        interface: "MvccStore::new(), begin() -> MvccTransaction, commit(tx) -> Result<u64, Conflict>, get_at(&key, version), current_version(), gc(oldest_needed)",
        name: "Snapshot-isolated MVCC store",
        purpose: "Read consistent snapshots while writers commit under read-write conflict validation.",
        assumption: "Transactions materialize their snapshot at begin, suiting small maps. Conflicts return the transaction for retry.",
        example: "Let reports read a stable snapshot while writes proceed.",
        requires: &[],
        aliases: &["mvcc store", "snapshot isolation", "multi version store"],
    }
}
