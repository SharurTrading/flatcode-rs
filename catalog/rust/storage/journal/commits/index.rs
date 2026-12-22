modules! {
    "storage.commit_codec@0.1.0" => "commit_codec.rs" {
        binding: stringify!(use app_components::commit_codec::encode_commit;),
        interface: "encode_commit(revision: u64, mutations: &[Mutation], max_payload: NonZeroU32) -> io::Result<Vec<u8>>; decode_commit(payload: &[u8]) -> io::Result<CommitRecord>",
        name: "Ordered commit codec",
        purpose: "Encode and decode one complete positive-revision, nonempty ordered mutation batch.",
        assumption: "Encoding enforces payload limit; decode a complete already-bounded payload. Repeated keys are applied in order.",
        example: "Serialize all writes in one optimistic transaction into one frame.",
        requires: &["storage.mutation@0.1.0"],
        aliases: &[
            "transaction codec",
            "append log payload",
            "batch serialization",
            "write ahead log record",
        ],
    }
    "storage.read_commit_page@0.1.0" => "read_commit_page.rs" {
        binding: stringify!(use app_components::read_commit_page::read_commit_page;),
        interface: "read_commit_page(reader: &mut impl Read, max_payload: NonZeroU32, cursor: u64, limit: NonZeroUsize) -> io::Result<CommitPage>",
        name: "Incremental journal commit export",
        purpose: "Validate contiguous journal revisions through EOF and return a bounded page after the cursor plus the endpoint.",
        assumption: "Reader starts at beginning of a stable journal. Export is a full scan and rejects damaged suffixes.",
        example: "Export the next 100 commits for incremental synchronization.",
        requires: &["storage.commit_codec@0.1.0", "storage.read_record_frame@0.1.0", "storage.mutation@0.1.0", "storage.record_frame@0.1.0"],
        aliases: &[
            "pull changes",
            "commit export",
            "incremental replay",
            "changes since revision",
        ],
    }
    "storage.commit_batcher@0.1.0" => "commit_batcher.rs" {
        binding: stringify!(use app_components::commit_batcher::CommitBatcher;),
        interface: "CommitBatcher::new(max_records, max_bytes), push(record, record_bytes) -> Option<Vec<T>>, flush(), pending_count()",
        name: "Group commit batcher",
        purpose: "Group records into batches bounded by count or bytes for group commit.",
        assumption: "The caller supplies each record's encoded size. An oversized single record flushes alone.",
        example: "Commit journal records in batches without unbounded buffering.",
        requires: &[],
        aliases: &["commit batcher", "group commit", "batch by bytes"],
    }
    "storage.commit_index@0.1.0" => "commit_index.rs" {
        binding: stringify!(use app_components::commit_index::CommitIndex;),
        interface: "CommitIndex::new(stride), record(seq, offset), offset_at_or_before(seq), last_indexed(), latest_seq()",
        name: "Sparse commit offset index",
        purpose: "Index every stride-th commit offset so recovery can seek near a sequence.",
        assumption: "Sequences start at 1 and arrive in order; offsets must not regress.",
        example: "Seek into a journal near a checkpoint sequence.",
        requires: &[],
        aliases: &["commit index", "sparse offset index", "journal seek index"],
    }
    "storage.journal_compactor@0.1.0" => "journal_compactor.rs" {
        binding: stringify!(use app_components::journal_compactor::compact_journal;),
        interface: "compact_journal(bytes, max_payload, key_of) -> CompactedJournal",
        name: "Journal compactor",
        purpose: "Rewrite a journal keeping only the last record per key from its valid prefix.",
        assumption: "A torn or corrupt tail is excluded and reported through the recovery stop.",
        example: "Shrink a journal before archiving it.",
        requires: &["storage.journal_recovery_scan@0.1.0", "storage.stream_compaction@0.1.0", "storage.record_frame@0.1.0"],
        aliases: &["journal compactor", "compact journal", "last record per key"],
    }
}
