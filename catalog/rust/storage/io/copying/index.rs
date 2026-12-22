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
}
