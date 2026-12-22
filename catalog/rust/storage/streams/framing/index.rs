modules! {
    "storage.line_accumulator@0.1.0" => "line_accumulator.rs" {
        binding: stringify!(use app_components::line_accumulator::LineAccumulator;),
        interface: "LineAccumulator::new(max_line), push(chunk:&[u8])->Result<Vec<Vec<u8>>,LineLimit>, finish()->Option<Vec<u8>>",
        name: "Incremental line framing",
        purpose: "Frame arbitrarily chunked bytes into LF-terminated lines with bounded retained state.",
        assumption: "LF is removed from output; all other bytes are retained; final unterminated input is returned separately. A rejected chunk leaves previous state intact.",
        example: "LineAccumulator::new(max_line_bytes)",
        requires: &[],
        aliases: &["chunked line reader", "split LF records"],
    }
    "storage.length_frame_accumulator@0.1.0" => "length_frame_accumulator.rs" {
        binding: stringify!(use app_components::length_frame_accumulator::LengthFrameAccumulator;),
        interface: "LengthFrameAccumulator::new(max_payload), push(chunk:&[u8])->Result<Vec<Vec<u8>>,FrameError>, is_between_frames()->bool",
        name: "Length frame accumulator",
        purpose: "Frame incremental binary data with a little-endian 32-bit payload length.",
        assumption: "Input is one concatenated sequence of frames; rejected chunks leave state intact; zero-length frames are valid.",
        example: "LengthFrameAccumulator::new(max_payload)",
        requires: &[],
        aliases: &["length frame accumulator"],
    }
    "storage.utf8_chunk_decoder@0.1.0" => "utf8_chunk_decoder.rs" {
        binding: stringify!(use app_components::utf8_chunk_decoder::Utf8ChunkDecoder;),
        interface: "Utf8ChunkDecoder::default(), push(bytes:&[u8])->Result<String,Utf8Error>, pending_bytes()->usize, finish()->Result<(),IncompleteUtf8>",
        name: "UTF-8 chunk decoder",
        purpose: "Decode UTF-8 from arbitrary byte-chunk boundaries while retaining incomplete final scalars.",
        assumption: "Malformed chunks are rejected without changing previously retained bytes; UTF-8 error offsets refer to retained prefix plus supplied chunk.",
        example: "Utf8ChunkDecoder::default()",
        requires: &[],
        aliases: &["utf8 chunk decoder", "incremental UTF-8"],
    }
    "storage.delimiter_accumulator@0.1.0" => "delimiter_accumulator.rs" {
        binding: stringify!(use app_components::delimiter_accumulator::DelimiterAccumulator;),
        interface: "DelimiterAccumulator::new(delimiter,max_payload)->Option<Self>, push(chunk)->Result<Vec<Vec<u8>>,DelimiterLimit>, finish()->Result<Option<Vec<u8>>,DelimiterLimit>",
        name: "Delimiter accumulator",
        purpose: "Frame incremental bytes by a nonempty multi-byte delimiter, including delimiters spanning chunk boundaries.",
        assumption: "Delimiter bytes are excluded from output. Maximum retained non-delimiter payload length is bounded; rejected chunks leave prior state intact.",
        example: "DelimiterAccumulator::new(delimiter, max_payload)",
        requires: &["data.prefix_function@0.1.0"],
        aliases: &["delimiter accumulator"],
    }
    "storage.chunk_reassembler@0.1.0" => "chunk_reassembler.rs" {
        binding: stringify!(use app_components::chunk_reassembler::ChunkReassembler;),
        interface: "ChunkReassembler::new(total_chunks, max_total_bytes), insert(index, chunk) -> Result<InsertOutcome, InsertError>, missing_indexes(), assemble() -> Option<Vec<u8>>",
        name: "Indexed chunk reassembler",
        purpose: "Reassemble indexed chunks received in any order into one payload under a byte limit.",
        assumption: "An identical re-insert is ignored, a conflicting one is returned, and every rejection returns the chunk.",
        example: "Rebuild an upload from out-of-order parts.",
        requires: &[],
        aliases: &["chunk reassembler", "reassemble chunks", "out of order chunks", "multipart assembly"],
    }
    "storage.cobs_codec@0.1.0" => "cobs_codec.rs" {
        binding: stringify!(use app_components::cobs_codec::cobs_encode;),
        interface: "cobs_encode(input, out), cobs_decode(input) -> Result<Vec<u8>, CobsError>",
        name: "COBS codec",
        purpose: "Encode bytes so the output never contains zero, and decode them back exactly.",
        assumption: "No trailing zero delimiter is emitted or expected; the caller adds one if its framing needs it.",
        example: "Stuff packets so zero delimits them on a serial stream.",
        requires: &[],
        aliases: &["cobs", "byte stuffing", "zero elimination"],
    }
    "storage.varint_frame_accumulator@0.1.0" => "varint_frame_accumulator.rs" {
        binding: stringify!(use app_components::varint_frame_accumulator::VarintFrameAccumulator;),
        interface: "VarintFrameAccumulator::new(max_frame_bytes), push(bytes), next_frame() -> Result<Option<Vec<u8>>, FrameError>",
        name: "Varint length frame accumulator",
        purpose: "Frame arbitrarily chunked bytes by canonical varint length prefixes under a size limit.",
        assumption: "The first corrupt or oversized prefix poisons the stream; no resynchronization is attempted.",
        example: "Split a socket stream into length-prefixed messages.",
        requires: &["storage.varint_codec@0.1.0"],
        aliases: &["varint framing", "leb128 frames", "incremental frame parser"],
    }
    "storage.delimited_frame_writer@0.1.0" => "delimited_frame_writer.rs" {
        binding: stringify!(use app_components::delimited_frame_writer::write_delimited_frame;),
        interface: "write_delimited_frame(writer, payload, delimiter, max_payload) -> Result<(), DelimitedWriteError>",
        name: "Delimited frame writer",
        purpose: "Write one validated single-byte-delimited frame matching the delimiter accumulator.",
        assumption: "Validation errors write nothing. The delimiter is excluded from payload length checks.",
        example: "Append newline-delimited records to a stream.",
        requires: &[],
        aliases: &["delimited frame writer", "delimiter framing", "line frame writer"],
    }
}
