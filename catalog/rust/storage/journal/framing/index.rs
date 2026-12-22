modules! {
    "storage.inspect_journal@0.1.0" => "inspect_journal.rs" {
        binding: stringify!(use app_components::inspect_journal::inspect_journal;),
        interface: "inspect_journal(reader: &mut (impl Read + Seek), max_payload: NonZeroU32) -> Result<JournalPrefix, JournalDamage>",
        name: "Inspect confirmed journal prefix",
        purpose: "Find the end offset of the last accepted frame and report any failure without truncating the journal.",
        assumption: "Reader starts at a frame boundary and underlying bytes remain stable. Caller decides repair policy.",
        example: "Inspect a damaged journal before an explicit repair.",
        requires: &["storage.read_record_frame@0.1.0"],
        aliases: &[
            "recoverable prefix",
            "journal inspection",
            "corrupt log report",
            "valid prefix",
            "torn tail detection",
        ],
    }
    "storage.read_record_frame@0.1.0" => "read_record_frame.rs" {
        binding: stringify!(use app_components::read_record_frame::read_record_frame;),
        interface: "read_record_frame(reader: &mut impl Read, max_payload: NonZeroU32) -> io::Result<Option<Vec<u8>>>",
        name: "Strict framed record decoding",
        purpose: "Read exactly one bounded record and verify magic and checksum; distinguish clean end from a partial record.",
        assumption: "Reader begins at a frame boundary. CRC is non-cryptographic. No resynchronization.",
        example: "Replay frames until clean EOF; reject a torn tail.",
        requires: &["storage.record_checksum@0.1.0"],
        aliases: &[
            "read binary frames",
            "torn write",
            "record decoder",
            "framed replay",
            "checksum validation",
        ],
    }
    "storage.record_checksum@0.1.0" => "record_checksum.rs" {
        binding: stringify!(use app_components::record_checksum::record_checksum;),
        interface: "record_checksum(bytes: &[u8]) -> u32",
        name: "Record CRC-32 checksum",
        purpose: "Compute the IEEE CRC-32 checksum to detect accidental record corruption.",
        assumption: "Checksum is not authentication; collisions are possible.",
        example: "Compare checksums when writing and reading a binary record.",
        requires: &[],
        aliases: &[
            "crc32",
            "checksum",
            "record corruption",
            "integrity checksum",
        ],
    }
    "storage.record_frame@0.1.0" => "record_frame.rs" {
        binding: stringify!(use app_components::record_frame::record_frame;),
        interface: "record_frame(payload: &[u8], max_payload: NonZeroU32) -> io::Result<Vec<u8>>",
        name: "Bounded binary record framing",
        purpose: "Encode a payload with versioned magic, length and CRC-32.",
        assumption: "Limit applies to payload bytes. Checksum detects accidental corruption.",
        example: "Wrap a serialized transaction before append.",
        requires: &["storage.record_checksum@0.1.0"],
        aliases: &[
            "record envelope",
            "length prefix",
            "framed log",
            "binary framing",
        ],
    }
    "storage.segment_rotation@0.1.0" => "segment_rotation.rs" {
        binding: stringify!(use app_components::segment_rotation::SegmentRotationPolicy;),
        interface: "SegmentRotationPolicy::new(max_segment_bytes, max_segment_age_ticks), should_rotate(current_segment_bytes, next_record_bytes, opened_at_tick, now_tick) -> bool",
        name: "Journal segment rotation policy",
        purpose: "Decide whether to rotate a journal segment before the next record by size or age.",
        assumption: "Zero age disables age rotation. An empty segment never rotates, so an oversized record lands alone in it.",
        example: "Roll a write-ahead log segment before it outgrows its size cap.",
        requires: &[],
        aliases: &["segment rotation", "log rotation policy", "segment rollover"],
    }
    "storage.journal_retention@0.1.0" => "journal_retention.rs" {
        binding: stringify!(use app_components::journal_retention::deletable_segments;),
        interface: "deletable_segments(segments, checkpoint_sequence, keep_newest_segments) -> Vec<I>",
        name: "Checkpoint journal retention",
        purpose: "Select journal segments a checkpoint makes deletable.",
        assumption: "Segments are ordered oldest to newest. The newest kept segments and the final active segment always survive.",
        example: "Delete log segments fully below the recovery checkpoint.",
        requires: &[],
        aliases: &["journal retention", "deletable segments", "segment cleanup", "checkpoint retention"],
    }
    "storage.journal_recovery_scan@0.1.0" => "journal_recovery_scan.rs" {
        binding: stringify!(use app_components::journal_recovery_scan::recover_valid_prefix;),
        interface: "recover_valid_prefix(input, max_payload) -> RecoveryScan",
        name: "Journal valid-prefix recovery",
        purpose: "Recover every framed payload before the first invalid frame and report where recovery stopped and why.",
        assumption: "Input must start at a frame boundary. No resynchronization past a bad frame is attempted.",
        example: "Salvage confirmed records from a journal with a torn tail.",
        requires: &["storage.read_record_frame@0.1.0", "storage.record_frame@0.1.0"],
        aliases: &["valid prefix recovery", "journal recovery", "torn tail scan"],
    }
    "storage.journal_segment_reader@0.1.0" => "journal_segment_reader.rs" {
        binding: stringify!(use app_components::journal_segment_reader::read_segment_from;),
        interface: "read_segment_from(bytes, first_sequence, from_sequence, max_payload, max_records) -> SegmentRead",
        name: "Journal segment reader",
        purpose: "Read sequenced records from one journal segment starting at a requested sequence.",
        assumption: "Recovery stops at the first invalid frame with the shared recovery stop semantics.",
        example: "Resume reading a segment from a checkpoint sequence.",
        requires: &["storage.journal_recovery_scan@0.1.0"],
        aliases: &["segment reader", "journal resume", "read from sequence"],
    }
}
