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
}
