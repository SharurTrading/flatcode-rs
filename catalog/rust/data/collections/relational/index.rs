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
}
