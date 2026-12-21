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
}
