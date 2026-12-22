modules! {
    "storage.bounded_relay@0.1.0" => "bounded_relay.rs" {
        binding: stringify!(use app_components::bounded_relay::BoundedRelay;),
        interface: "BoundedRelay::new(limit:usize,chunk_size:NonZeroUsize), relay(reader:&mut impl Read,writer:&mut impl Write)->Result<usize,RelayError>, copied()->usize, pending()->&[u8], into_pending()->PendingWrite",
        name: "Bounded recoverable stream relay",
        purpose: "Copy a bounded byte stream into a writer while retaining read-but-unwritten bytes across partial write failures and distinguishing exact EOF from excess input.",
        assumption: "Flushes buffered bytes before reading more; probes one extra byte at the exact limit; Interrupted is retried; allocates at most min(remaining_budget, chunk_size); flushing and durability belong to the caller.",
        example: "BoundedRelay::new(limit, chunk_size).relay(&mut reader, &mut writer)",
        requires: &["storage.pending_write@0.1.0", "storage.write_all_counted@0.1.0"],
        aliases: &[
            "bounded copy",
            "recoverable io copy",
            "copy stream with limit",
            "relay bytes without losing data",
            "partial write copy",
        ],
    }
    "storage.checkpointed_copy@0.1.0" => "checkpointed_copy.rs" {
        binding: stringify!(use app_components::checkpointed_copy::checkpointed_copy;),
        interface: "checkpointed_copy(reader, writer, buffer, checkpoint_every_bytes, on_checkpoint) -> io::Result<u64>",
        name: "Checkpointed stream copy",
        purpose: "Copy a stream while reporting flushed checkpoint totals the caller can resume from.",
        assumption: "The writer flushes before each checkpoint callback; exactly one final checkpoint reports the end total.",
        example: "Copy a backup while persisting resumable progress.",
        requires: &[],
        aliases: &["checkpointed copy", "copy with checkpoints", "resumable copy"],
    }
    "storage.verified_copy@0.1.0" => "verified_copy.rs" {
        binding: stringify!(use app_components::verified_copy::verified_copy;),
        interface: "copy_with_checksum(reader, writer) -> io::Result<CopyReceipt>, verified_copy(reader, writer, expected_checksum)",
        name: "Checksummed stream copy",
        purpose: "Copy a stream while counting bytes and computing its CRC-32, optionally verified against an expected value.",
        assumption: "On mismatch the bytes were already written; verification detects after the fact.",
        example: "Copy a downloaded artifact and reject it when its checksum differs.",
        requires: &["storage.counting_reader@0.1.0", "storage.checksum_writer@0.1.0"],
        aliases: &["verified copy", "checksum copy", "copy receipt"],
    }
    "storage.import_pipeline@0.1.0" => "import_pipeline.rs" {
        binding: stringify!(use app_components::import_pipeline::import_framed_records;),
        interface: "import_framed_records(reader, max_payload, max_records, max_batch_bytes, sink) -> Result<ImportReport, ImportError>",
        name: "Framed record import pipeline",
        purpose: "Stream length-prefixed records into bounded batches for a sink, counting bytes read.",
        assumption: "A sink error aborts with the committed record count. Batch limits follow the commit batcher.",
        example: "Import a framed backup in commit-sized batches.",
        requires: &["storage.frame_iterator@0.1.0", "storage.commit_batcher@0.1.0", "storage.counting_reader@0.1.0"],
        aliases: &["import pipeline", "framed import", "record importer"],
    }
    "storage.export_pipeline@0.1.0" => "export_pipeline.rs" {
        binding: stringify!(use app_components::export_pipeline::export_framed_records;),
        interface: "export_framed_records(writer, records, max_payload) -> Result<ExportReceipt, ExportError>",
        name: "Framed record export pipeline",
        purpose: "Write records as length-prefixed frames under one running checksum receipt.",
        assumption: "An oversized record aborts after earlier records were already written.",
        example: "Export records with a verifiable transfer checksum.",
        requires: &["storage.length_prefixed_writer@0.1.0", "storage.checksum_writer@0.1.0"],
        aliases: &["export pipeline", "framed export", "record exporter"],
    }
}
