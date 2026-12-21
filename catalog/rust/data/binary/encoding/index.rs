modules! {
    "data.encode_unsigned_leb128@0.1.0" => "encode_unsigned_leb128.rs" {
        binding: stringify!(use app_components::encode_unsigned_leb128::encode_unsigned_leb128;),
        interface: "encode_unsigned_leb128(mut value: u64) -> Vec<u8>",
        name: "Encode unsigned LEB128",
        purpose: "Encode an unsigned integer in canonical little-endian base-128 variable-length form.",
        assumption: "Each nonfinal byte uses its high bit as continuation; every u64 fits at most ten bytes.",
        example: "encode_unsigned_leb128(value)",
        requires: &[],
        aliases: &["encode unsigned leb128"],
    }
    "data.decode_unsigned_leb128@0.1.0" => "decode_unsigned_leb128.rs" {
        binding: stringify!(use app_components::decode_unsigned_leb128::decode_unsigned_leb128;),
        interface: "decode_unsigned_leb128(bytes: &[u8]) -> Option<(u64, usize)>",
        name: "Decode unsigned LEB128",
        purpose: "Decode one canonical unsigned base-128 integer and return the consumed byte count.",
        assumption: "Rejects unterminated, redundant and overflowing encodings; trailing unrelated bytes remain unconsumed.",
        example: "decode_unsigned_leb128(&bytes)",
        requires: &[],
        aliases: &["decode unsigned leb128"],
    }
    "data.encode_base64_standard@0.1.0" => "encode_base64_standard.rs" {
        binding: stringify!(use app_components::encode_base64_standard::encode_base64_standard;),
        interface: "encode_base64_standard(bytes: &[u8], max_chars: usize) -> Option<String>",
        name: "Encode Base64 standard",
        purpose: "Encode bytes with the standard Base64 alphabet and canonical terminal padding.",
        assumption: "Output character ceiling is checked before allocation; no whitespace or URL-specific alphabet is emitted.",
        example: "encode_base64_standard(&bytes, max_chars)",
        requires: &[],
        aliases: &["encode base64 standard"],
    }
    "data.decode_base64_standard@0.1.0" => "decode_base64_standard.rs" {
        binding: stringify!(use app_components::decode_base64_standard::decode_base64_standard;),
        interface: "decode_base64_standard(text: &str, max_bytes: usize) -> Option<Vec<u8>>",
        name: "Decode Base64 standard",
        purpose: "Decode canonical padded standard Base64 while checking output limits and unused tail bits.",
        assumption: "Input must be ASCII with length divisible by four, no whitespace and padding only in the final group.",
        example: "decode_base64_standard(&text, max_bytes)",
        requires: &[],
        aliases: &["decode base64 standard"],
    }
}
