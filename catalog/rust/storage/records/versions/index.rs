modules! {
    "storage.coalesce_mutations@0.1.0" => "coalesce_mutations.rs" {
        binding: stringify!(use app_components::coalesce_mutations::coalesce_mutations;),
        interface: "coalesce_mutations(mutations: Vec<Mutation>) -> Vec<Mutation>",
        name: "Coalesce final-state record changes",
        purpose: "Retain the final mutation for each key in deterministic order.",
        assumption: "Only final materialized state is preserved; intermediate events are discarded.",
        example: "Compact pending edits before writing a new batch.",
        requires: &["storage.mutation@0.1.0"],
        aliases: &[
            "compact mutations",
            "deduplicate pending changes",
            "last write per key",
            "coalesced batch",
        ],
    }
    "storage.conditional_mutations@0.1.0" => "conditional_mutations.rs" {
        binding: stringify!(use app_components::conditional_mutations::conditional_mutations;),
        interface: "conditional_mutations(records: &BTreeMap<Vec<u8>, Vec<u8>>, conditions: &[ConditionalMutation]) -> Result<Vec<Mutation>, ConditionError>",
        name: "Multi-key value preconditions",
        purpose: "Validate expected values against a common snapshot and produce ordered mutations only if all conditions hold.",
        assumption: "Caller commits against the tested snapshot revision to avoid races. Duplicate keys are rejected.",
        example: "Require both records to have their expected values before committing replacement values.",
        requires: &["storage.mutation@0.1.0"],
        aliases: &[
            "compare and swap",
            "conditional updates",
            "optimistic value preconditions",
            "atomic precheck",
        ],
    }
    "storage.historical_records@0.1.0" => "historical_records.rs" {
        binding: stringify!(use app_components::historical_records::HistoricalRecords;),
        interface: "HistoricalRecords::default(); apply(revision: u64, mutations: &[Mutation]) -> Result<(), HistoryRevisionError>; get_at(key: &[u8], revision: u64) -> Result<Option<&[u8]>, HistoryRevisionError>",
        name: "Point-in-time record history",
        purpose: "Retain record versions and deletes across contiguous revisions for historical lookup.",
        assumption: "History is in memory and unbounded. Repeated keys retain the last value in each revision.",
        example: "Inspect a record before a later overwrite or deletion.",
        requires: &["storage.mutation@0.1.0"],
        aliases: &[
            "time travel records",
            "point in time lookup",
            "version history",
            "historical tombstones",
        ],
    }
    "storage.mutation@0.1.0" => "mutation.rs" {
        binding: stringify!(use app_components::mutation::Mutation;),
        interface: "Mutation::{Put { key: Vec<u8>, value: Vec<u8> }, Delete { key: Vec<u8> }}; key(), apply(&mut BTreeMap)",
        name: "Byte record mutation",
        purpose: "Represent and apply ordered writes and deletes, reporting the prior value.",
        assumption: "Empty keys and values are valid. Delete of absent key is a no-op.",
        example: "Apply the operations in a decoded commit to a record map.",
        requires: &[],
        aliases: &[
            "put delete",
            "record operations",
            "key value mutation",
            "change command",
        ],
    }
    "storage.revisioned_records@0.1.0" => "revisioned_records.rs" {
        binding: stringify!(use app_components::revisioned_records::RevisionedRecords;),
        interface: "RevisionedRecords::default(), from_checkpoint(revision: u64, records: BTreeMap<Vec<u8>, Vec<u8>>), apply(revision: u64, mutations: &[Mutation]) -> Result<(), RevisionError>, records(), revision()",
        name: "Contiguous revision record projection",
        purpose: "Apply ordered batches to current records only when revisions are contiguous.",
        assumption: "Checkpoint, if provided, is caller-validated. Empty batches are rejected.",
        example: "Replay decoded commits into a materialized key-value map.",
        requires: &["storage.mutation@0.1.0"],
        aliases: &[
            "materialized records",
            "replay projection",
            "revision sequence",
            "revisioned key value map",
        ],
    }
    "storage.undo_mutations@0.1.0" => "undo_mutations.rs" {
        binding: stringify!(use app_components::undo_mutations::undo_mutations;),
        interface: "undo_mutations(records: &BTreeMap<Vec<u8>, Vec<u8>>, mutations: &[Mutation]) -> Vec<Mutation>",
        name: "Capture inverse record mutations",
        purpose: "Capture actual previous values for all touched keys, reversing the batch when applied immediately after it.",
        assumption: "Input is the actual pre-batch state. Applying inverse after intervening changes can overwrite them.",
        example: "Construct undo operations before committing an edit.",
        requires: &["storage.mutation@0.1.0"],
        aliases: &[
            "undo log",
            "inverse batch",
            "rollback changes",
            "capture previous values",
        ],
    }
    "storage.version_gc@0.1.0" => "version_gc.rs" {
        binding: stringify!(use app_components::version_gc::versions_to_delete;),
        interface: "versions_to_delete(versions, keep_last, keep_after_tick) -> Vec<usize>",
        name: "Version retention planner",
        purpose: "Plan which superseded record versions may be deleted under count and age retention.",
        assumption: "Input groups by consecutive equal keys in ascending version order. The newest version per key is never deleted.",
        example: "Prune old record revisions while keeping recent history.",
        requires: &[],
        aliases: &["version gc", "version retention", "revision pruning"],
    }
}
