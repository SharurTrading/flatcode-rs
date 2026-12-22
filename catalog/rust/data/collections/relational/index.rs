modules! {
    "data.unique_key_index@0.1.0" => "unique_key_index.rs" {
        binding: stringify!(use app_components::unique_key_index::unique_key_index;),
        interface: "unique_key_index<T,K:Ord>(rows:&[T], key:impl FnMut(&T)->K) -> Result<BTreeMap<K,usize>,DuplicatePosition>",
        name: "Unique key lookup",
        purpose: "Index records by key; report first and repeated positions instead of replacing a record.",
        assumption: "Caller key defines identity and ordering; first repeated key stops indexing.",
        example: "Index a warehouse's rows by product code.",
        requires: &[],
        aliases: &["unique index", "duplicate positions", "lookup table"],
    }
    "data.lookup_join@0.1.0" => "lookup_join.rs" {
        binding: stringify!(use app_components::lookup_join::lookup_join;),
        interface: "lookup_join(left:&[L],right:&[R],left_key,right_key)->Result<Vec<(&L,Option<&R>)>,DuplicatePosition>",
        name: "Many-to-one lookup join",
        purpose: "Attach optional reference records to each input row without silently resolving duplicate reference keys.",
        assumption: "The right side is unique; left rows can repeat keys and retain order; unmatched references are absent.",
        example: "Attach customer information to every order.",
        requires: &["data.unique_key_index@0.1.0"],
        aliases: &["dimension join", "foreign lookup", "left join"],
    }
    "data.bounded_join@0.1.0" => "bounded_join.rs" {
        binding: stringify!(use app_components::bounded_join::bounded_join;),
        interface: "bounded_join(left,right,left_key,right_key,max_rows)->Result<Vec<(&L,&R)>,JoinLimit>",
        name: "Bounded many-to-many join",
        purpose: "Expand matching records in left then right input order only if the result fits a caller-provided row limit.",
        assumption: "Keys define equality; unmatched rows vanish; row limit includes every matched pair.",
        example: "Prevent unexpectedly large fact-table joins.",
        requires: &[],
        aliases: &["join cardinality limit", "bounded inner join", "many to many"],
    }
    "data.full_key_join@0.1.0" => "full_key_join.rs" {
        binding: stringify!(use app_components::full_key_join::full_key_join;),
        interface: "full_key_join(left,right,left_key,right_key)->Result<Vec<(Option<&L>,Option<&R>)>,FullJoinError>",
        name: "Unique full outer join",
        purpose: "Return all unique keys across two inputs, aligning paired records and retaining unmatched rows.",
        assumption: "Each side must have unique keys. Output is in ascending key order.",
        example: "Compare two independently keyed inventory files.",
        requires: &["data.unique_key_index@0.1.0"],
        aliases: &["outer join", "align key sets", "compare indexes"],
    }
    "data.join_fanout@0.1.0" => "join_fanout.rs" {
        binding: stringify!(use app_components::join_fanout::join_fanout;),
        interface: "join_fanout(left,right,left_key,right_key)->Result<BTreeMap<K,u128>,FanoutOverflow>",
        name: "Join cardinality inspection",
        purpose: "Calculate how many matched pairs each left key expands to, with explicit checked arithmetic.",
        assumption: "Right records can repeat keys. Output counts include zero matches for left-only keys.",
        example: "Identify keys that would dominate an expanded report.",
        requires: &[],
        aliases: &["join explosion", "cardinality preflight", "count join matches"],
    }
    "data.group_reductions@0.1.0" => "group_reductions.rs" {
        binding: stringify!(use app_components::group_reductions::group_reductions;),
        interface: "group_reductions(rows,key,initial,reduce)->Result<BTreeMap<K,A>,ReductionFailure<E>>",
        name: "Fallible keyed reduction",
        purpose: "Reduce records into independent keyed accumulators and identify the original row on reduction failure.",
        assumption: "Caller provides initial accumulator and reduction logic. Groups process rows in input order.",
        example: "Accumulate invoice totals per account with checked addition.",
        requires: &[],
        aliases: &["group aggregate", "fallible fold by key", "group totals"],
    }
    "data.reconcile_totals@0.1.0" => "reconcile_totals.rs" {
        binding: stringify!(use app_components::reconcile_totals::reconcile_totals;),
        interface: "reconcile_totals(left,right,left_entry,right_entry)->Result<BTreeMap<K,(Option<u64>,Option<u64>)>,TotalsError>",
        name: "Grouped total discrepancies",
        purpose: "Compare checked totals across two collections, retaining one-sided and unequal totals in key order.",
        assumption: "Unsigned amounts use common units. Zero-valued present keys remain observable.",
        example: "Reconcile invoiced and dispatched quantities by item.",
        requires: &["data.group_reductions@0.1.0"],
        aliases: &["aggregate reconciliation", "grouped discrepancies", "compare group totals"],
    }
    "data.anti_join@0.1.0" => "anti_join.rs" {
        binding: stringify!(use app_components::anti_join::anti_join;),
        interface: "anti_join(left, right, left_key, right_key) -> Vec<&L>, semi_join(left, right, left_key, right_key) -> Vec<&L>",
        name: "Order-preserving anti-join and semi-join",
        purpose: "Filter left rows by absence or presence of their key in right while keeping left order and multiplicity.",
        assumption: "Duplicate keys in right do not multiply left rows. Output borrows from left.",
        example: "anti_join(&orders, &shipped, |o| o.0, |id| *id)",
        requires: &[],
        aliases: &["anti join", "semi join", "unmatched rows", "filter by key set"],
    }
    "data.record_reconciliation@0.1.0" => "record_reconciliation.rs" {
        binding: stringify!(use app_components::record_reconciliation::reconcile_records;),
        interface: "reconcile_records(left, right, left_key, right_key, left_payload, right_payload) -> Result<ReconciliationDiff, ReconcileError>",
        name: "Heterogeneous record reconciliation",
        purpose: "Align two unique-keyed collections of distinct record types via caller payload projections into unchanged, changed, left-only and right-only buckets in key order.",
        assumption: "Duplicate keys on either side return a side-tagged error with exact DuplicatePosition indices. Left duplicates are checked first.",
        example: "reconcile_records(&source, &target, lk, rk, lp, rp)",
        requires: &["data.unique_key_index@0.1.0"],
        aliases: &["heterogeneous reconciliation", "projected record diff", "sync comparison", "cross type diff"],
    }
    "data.asof_range_join@0.1.0" => "asof_range_join.rs" {
        binding: stringify!(use app_components::asof_range_join::asof_range_join;),
        interface: "asof_range_join(left: &[(K, u64, L)], right: &[(K, u64, R)], max_age: Option<u64>) -> Vec<(&K, u64, &L, Option<(u64, &R)>)>",
        name: "Keyed as-of range join",
        purpose: "Align left (key, tick, value) records to the latest right record for the same key at or before tick within an optional staleness window without cloning values.",
        assumption: "Inputs may be unsorted. Equal right timestamps select the last occurrence in input order. Output preserves left order and borrows values.",
        example: "asof_range_join(&trades, &quotes, Some(max_age))",
        requires: &[],
        aliases: &["keyed as of join", "point in time join", "nearest prior match", "staleness window join"],
    }
    "data.hash_bucket_partition@0.1.0" => "hash_bucket_partition.rs" {
        binding: stringify!(use app_components::hash_bucket_partition::hash_bucket_partition;),
        interface: "hash_bucket_partition(items: &[T], bucket_count: NonZeroUsize, hash) -> BucketPartition<'_, T>",
        name: "Deterministic hash bucket partition",
        purpose: "Partition borrowed items into fixed buckets by caller-supplied u64 hash while reporting exact per-bucket sizes and max/min skew ratio in basis points.",
        assumption: "Caller supplies deterministic hash. skew_bps is None when any bucket is empty.",
        example: "hash_bucket_partition(&items, bucket_count, hash_fn)",
        requires: &[],
        aliases: &["bucket partitioning", "shard skew", "hash sharding", "partition balance"],
    }
    "data.referential_closure@0.1.0" => "referential_closure.rs" {
        binding: stringify!(use app_components::referential_closure::referential_closure;),
        interface: "referential_closure(children_by_parent: &BTreeMap<K, BTreeSet<K>>, roots: &[K]) -> Result<Vec<&K>, ReferenceCycleError<&K>>",
        name: "Cascading referential deletion closure",
        purpose: "Compute transitive dependency closure from root parents into child-first deletion order or return exact cycle members without stem nodes.",
        assumption: "Traversal is iterative. Unrelated cycles outside the reachable closure of roots are ignored. Unknown roots appear as leaves.",
        example: "referential_closure(&children_by_parent, &roots)",
        requires: &[],
        aliases: &["cascade delete order", "foreign key closure", "child first deletion", "reference cycle"],
    }
}
