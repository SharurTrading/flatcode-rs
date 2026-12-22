modules! {
    "storage.write_all_counted@0.1.0" => "write_all_counted.rs" {
        binding: stringify!(use app_components::write_all_counted::write_all_counted;),
        interface: "write_all_counted(writer:&mut impl Write,bytes:&[u8])->Result<(),WriteFailure>",
        name: "Write all counted",
        purpose: "Write all supplied bytes or return the exact successfully written prefix length with the I/O error.",
        assumption: "Interrupted writes are retried; a zero-byte write on nonempty data is treated as failure; the caller owns flushing and durability.",
        example: "write_all_counted(&mut writer, &bytes)",
        requires: &[],
        aliases: &["write all counted"],
    }
    "storage.quota_writer@0.1.0" => "quota_writer.rs" {
        binding: stringify!(use app_components::quota_writer::QuotaWriter;),
        interface: "QuotaWriter<W>::new(writer,limit:usize), Write, written(), remaining(), into_inner()",
        name: "Quota writer",
        purpose: "Adapt a writer to an exact logical byte quota while accounting for actual successful writes.",
        assumption: "Writing beyond the quota may first write a prefix within the remaining budget; the next nonempty write returns a typed quota error; flush behavior belongs to the destination.",
        example: "QuotaWriter::new(writer, limit)",
        requires: &[],
        aliases: &["quota writer"],
    }
    "storage.pending_write@0.1.0" => "pending_write.rs" {
        binding: stringify!(use app_components::pending_write::PendingWrite;),
        interface: "PendingWrite::new(bytes:Vec<u8>), write_remaining(writer:&mut impl Write)->Result<(),WriteFailure>, remaining(), written(), is_complete(), into_parts()",
        name: "Pending write",
        purpose: "Retain an owned output buffer and acknowledged prefix position across partial write failures.",
        assumption: "Retries must continue the same logical destination at its acknowledged position. Complete writes are not repeated; flushing and durability remain the caller's responsibility.",
        example: "PendingWrite::new(bytes)",
        requires: &["storage.write_all_counted@0.1.0"],
        aliases: &["pending write", "retry short write", "resume partial write"],
    }
    "storage.write_all_vectored_counted@0.1.0" => "write_all_vectored_counted.rs" {
        binding: stringify!(use app_components::write_all_vectored_counted::write_all_vectored_counted;),
        interface: "write_all_vectored_counted(writer:&mut impl Write,slices:&[&[u8]])->Result<usize,WriteFailure>",
        name: "Write all vectored counted",
        purpose: "Write disjoint byte slices via vectored I/O while returning the exact acknowledged prefix length on failure.",
        assumption: "Skips empty slices and retries Interrupted. Zero writes and invalid counts fail. The caller owns flushing and durability.",
        example: "write_all_vectored_counted(&mut writer, &[&header, payload])",
        requires: &["storage.write_all_counted@0.1.0"],
        aliases: &[
            "write all vectored",
            "vectored write",
            "scatter gather write",
            "write slices without copy",
            "header and body write",
        ],
    }
    "storage.checksum_writer@0.1.0" => "checksum_writer.rs" {
        binding: stringify!(use app_components::checksum_writer::ChecksumWriter;),
        interface: "ChecksumWriter::new(inner), checksum() -> u32, bytes_written(), into_inner()",
        name: "CRC-32 checksum writer",
        purpose: "Compute a CRC-32 IEEE checksum over the bytes a writer accepts.",
        assumption: "Only accepted bytes enter the checksum; flush does not change it.",
        example: "Checksum a journal record while streaming it to disk.",
        requires: &[],
        aliases: &["checksum writer", "crc32 writer", "crc writer", "hashing writer"],
    }
    "storage.tee_writer@0.1.0" => "tee_writer.rs" {
        binding: stringify!(use app_components::tee_writer::TeeWriter;),
        interface: "TeeWriter::new(first, second), get_refs(), into_inner() -> (A, B)",
        name: "Tee writer",
        purpose: "Mirror every accepted byte to two writers.",
        assumption: "If the second writer fails, the first already holds the bytes and a retry would duplicate them; suits mirror and audit sinks.",
        example: "Write each record to storage and an audit log together.",
        requires: &[],
        aliases: &["tee writer", "mirror writer", "dual sink writer"],
    }
    "storage.length_prefixed_writer@0.1.0" => "length_prefixed_writer.rs" {
        binding: stringify!(use app_components::length_prefixed_writer::write_length_prefixed_frame;),
        interface: "write_length_prefixed_frame(writer, payload, max_payload) -> Result<(), FrameWriteError>",
        name: "Length-prefixed frame writer",
        purpose: "Write one bounded frame in the format the length-prefixed reader reads.",
        assumption: "Oversize payloads write nothing. A mid-frame I/O error leaves a partial frame for the caller to discard.",
        example: "Frame each record appended to a stream file.",
        requires: &[],
        aliases: &["length prefixed write", "frame writer", "u32 length header"],
    }
    "storage.counting_writer@0.1.0" => "counting_writer.rs" {
        binding: stringify!(use app_components::counting_writer::CountingWriter;),
        interface: "CountingWriter::new(inner), bytes_written(), get_ref(), into_inner()",
        name: "Counting writer",
        purpose: "Count the bytes a writer actually accepts.",
        assumption: "Failed writes count nothing. Vectored writes count their accepted total.",
        example: "Report how many bytes an export really wrote.",
        requires: &[],
        aliases: &["counting writer", "byte counting sink", "written counter"],
    }
}
