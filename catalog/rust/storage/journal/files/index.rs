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
    "storage.save_session@0.1.0" => "save_session.rs" {
        architecture: true,
        binding: stringify!(use app_components::save_session::SaveSession;),
        interface: "SaveSession::start(store: LocalStore) -> io::Result<Self>, changed(), try_save(Vec<Mutation>) -> Result<(), Vec<Mutation>>, status() and finish(self) -> SaveStatus",
        name: "Background saves for editable local records",
        purpose: "Commit one journal batch off the caller thread. Keep newer edits dirty after an older save finishes.",
        assumption: "Read a fresh LocalStore before start. Call changed on every edit. Retain the draft, reopen on uncertain I/O. Finish blocks and never initiates writes.",
        example: "This module exports LocalStore, Mutation and SaveStatus::{Clean(u64), Modified, Saving, Failed(Arc<StoreError>), Uncertain(Arc<StoreError>), Interrupted}. Submit only when modified or retrying.",
        requires: &["storage.local_store@0.1.0", "storage.mutation@0.1.0", "backend.tracked_worker@0.1.0"],
        aliases: &["background save", "save without blocking", "persist edits", "dirty document", "save session"],
    }
    "storage.journal_writer@0.1.0" => "journal_writer.rs" {
        binding: stringify!(use app_components::journal_writer::JournalWriter;),
        interface: "JournalWriter::new(writer, policy, opened_at_tick, max_payload), append(payload), should_rotate(next_payload_len, now), rotate(next, now)",
        name: "Rotating journal segment writer",
        purpose: "Append checksummed record frames to one segment and ask the rotation policy before the next record.",
        assumption: "Framing adds twelve bytes per record. The caller flushes before rotating.",
        example: "Append commit records and roll segments at the size limit.",
        requires: &["storage.record_frame@0.1.0", "storage.segment_rotation@0.1.0"],
        aliases: &["journal writer", "segment writer", "log append"],
    }
    "storage.segment_index@0.1.0" => "segment_index.rs" {
        binding: stringify!(use app_components::segment_index::SegmentIndex;),
        interface: "SegmentIndex::append_segment(info), segment_for(sequence), segments_before(sequence), total_bytes(), last_sequence()",
        name: "Journal segment index",
        purpose: "Locate the journal segment holding a sequence across contiguous segments.",
        assumption: "Segments must be contiguous; the first segment may start at any sequence.",
        example: "Find which segment file to open for a recovery sequence.",
        requires: &[],
        aliases: &["segment index", "segment directory", "journal segments"],
    }
    "storage.durable_journal@0.1.0" => "durable_journal.rs" {
        binding: stringify!(use app_components::durable_journal::DurableJournal;),
        interface: "DurableJournal::open(path, max_payload), append(payload), commit(), recovered_records(), read_journal(path, max_payload)",
        name: "Durable file journal",
        purpose: "Open a journal file, truncate its torn tail, append framed records, and sync on commit.",
        assumption: "Opening discards recovered payloads after counting them; reading them is read_journal's job.",
        example: "Keep a crash-safe append-only record file.",
        requires: &["storage.record_frame@0.1.0", "storage.journal_recovery_scan@0.1.0"],
        aliases: &["durable journal", "file journal", "torn tail truncation"],
    }
}
