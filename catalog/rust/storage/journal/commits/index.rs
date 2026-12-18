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
}
