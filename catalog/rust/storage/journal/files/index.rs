modules! {
    "storage.journal_file@0.1.0" => "journal_file.rs" {
        binding: stringify!(use app_components::journal_file::JournalFile;),
        interface: "JournalFile::open(path: &Path, max_payload: NonZeroU32, replay: impl FnMut(&[u8]) -> io::Result<()>) -> io::Result<Self>; append(payload: &[u8]), is_poisoned()",
        name: "Locked append-only journal",
        purpose: "Lock and replay a framed file; append with content synchronization and reject future writes after uncertain I/O.",
        assumption: "Cooperating writers use supported file locking and do not replace active files. Directory durability is external. Replay callback sees valid prefixes.",
        example: "Open an event journal, replay payloads, append a new encoded event.",
        requires: &["storage.read_record_frame@0.1.0", "storage.record_frame@0.1.0"],
        aliases: &[
            "append only file",
            "transaction journal",
            "file locking",
            "sync data",
            "append and replay",
        ],
    }
    "storage.local_store@0.1.0" => "local_store.rs" {
        architecture: true,
        binding: stringify!(use app_components::local_store::LocalStore;),
        interface: "LocalStore::open(path: &Path, max_frame_bytes: NonZeroU32) -> Result<Self, StoreError>; get(key: &[u8]), revision(), commit(expected_revision: u64, mutations: &[Mutation]) -> Result<u64, StoreError>, is_poisoned()",
        name: "Local transactional record store",
        purpose: "Save a batch of changes together, reject stale revisions and recover records from a checksummed journal.",
        assumption: "Single cooperating writer; stable file path and consistent frame bound. Content sync is requested; directory and hardware durability are external. Poisoned reads expose last confirmed state.",
        example: "Open a file, read its revision, then commit a batch of Mutation::Put or Mutation::Delete.",
        requires: &["storage.commit_codec@0.1.0", "storage.journal_file@0.1.0", "storage.mutation@0.1.0", "storage.revisioned_records@0.1.0"],
        aliases: &[
            "local database",
            "embedded persistence",
            "on disk key value store",
            "optimistic transaction",
            "persistent offline records",
            "append log architecture",
        ],
    }
}
