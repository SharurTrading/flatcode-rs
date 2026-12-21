modules! {
    "data.decode_json_pointer_token@0.1.0" => "decode_json_pointer_token.rs" {
        binding: stringify!(use app_components::decode_json_pointer_token::decode_json_pointer_token;),
        interface: "decode_json_pointer_token(encoded: &str) -> Option<String>",
        name: "Unescape a JSON Pointer token",
        purpose: "Decode one JSON Pointer reference token according to its two tilde escapes.",
        assumption: "Only ~0 and ~1 are escapes. Raw slashes separate tokens and are invalid inside one token.",
        example: "decode_json_pointer_token(segment)",
        requires: &[],
        aliases: &["JSON Pointer unescape"],
    }
    "data.encode_json_pointer_token@0.1.0" => "encode_json_pointer_token.rs" {
        binding: stringify!(use app_components::encode_json_pointer_token::encode_json_pointer_token;),
        interface: "encode_json_pointer_token(token: &str) -> String",
        name: "Escape a JSON Pointer token",
        purpose: "Escape a single reference token using JSON Pointer tilde and slash encoding.",
        assumption: "All other Unicode characters are retained.",
        example: "encode_json_pointer_token(key)",
        requires: &[],
        aliases: &["JSON Pointer escape"],
    }
    "data.parse_json_pointer@0.1.0" => "parse_json_pointer.rs" {
        binding: stringify!(use app_components::parse_json_pointer::parse_json_pointer;),
        interface: "parse_json_pointer(pointer: &str) -> Option<Vec<String>>",
        name: "JSON Pointer path segments",
        purpose: "Parse a JSON Pointer into decoded path tokens.",
        assumption: "An empty pointer references the root; nonempty pointers must begin with slash; only ~0 and ~1 escapes are defined.",
        example: "parse_json_pointer(\"/orders/0/name\")",
        requires: &["data.decode_json_pointer_token@0.1.0"],
        aliases: &["RFC 6901", "JSON path tokens"],
    }
    "data.decode_hex_bytes@0.1.0" => "decode_hex_bytes.rs" {
        binding: stringify!(use app_components::decode_hex_bytes::decode_hex_bytes;),
        interface: "decode_hex_bytes(text: &str) -> Option<Vec<u8>>",
        name: "Decode hex bytes",
        purpose: "Decode an even-length ASCII hexadecimal string into bytes.",
        assumption: "Accepts either letter case; rejects odd length, whitespace and nonhexadecimal characters.",
        example: "decode_hex_bytes(&text)",
        requires: &[],
        aliases: &["decode hex bytes"],
    }
    "data.encode_hex_bytes@0.1.0" => "encode_hex_bytes.rs" {
        binding: stringify!(use app_components::encode_hex_bytes::encode_hex_bytes;),
        interface: "encode_hex_bytes(bytes: &[u8]) -> String",
        name: "Encode hex bytes",
        purpose: "Encode bytes into canonical two-digit lowercase ASCII hexadecimal text.",
        assumption: "Each byte contributes exactly two characters, retaining leading zeros.",
        example: "encode_hex_bytes(&bytes)",
        requires: &[],
        aliases: &["encode hex bytes"],
    }
    "data.base36_unsigned_decode@0.1.0" => "base36_unsigned_decode.rs" {
        binding: stringify!(use app_components::base36_unsigned_decode::base36_unsigned_decode;),
        interface: "base36_unsigned_decode(text: &str) -> Option<u64>",
        name: "Base36 unsigned decode",
        purpose: "Decode unsigned base-36 ASCII digits with checked accumulation.",
        assumption: "Accepts upper and lower case letters; empty text, signs and whitespace are invalid.",
        example: "base36_unsigned_decode(&text)",
        requires: &[],
        aliases: &["base36 unsigned decode"],
    }
    "data.base36_unsigned_encode@0.1.0" => "base36_unsigned_encode.rs" {
        binding: stringify!(use app_components::base36_unsigned_encode::base36_unsigned_encode;),
        interface: "base36_unsigned_encode(mut value: u64) -> String",
        name: "Base36 unsigned encode",
        purpose: "Encode an unsigned integer as canonical uppercase base-36 digits.",
        assumption: "Zero encodes as one zero; nonzero values have no redundant leading zeroes.",
        example: "base36_unsigned_encode(value)",
        requires: &[],
        aliases: &["base36 unsigned encode"],
    }
    "data.group_decimal_digits@0.1.0" => "group_decimal_digits.rs" {
        binding: stringify!(use app_components::group_decimal_digits::group_decimal_digits;),
        interface: "group_decimal_digits(value: i64, separator: char) -> String",
        name: "Group decimal digits",
        purpose: "Format signed decimal integers with three-digit groups.",
        assumption: "Retains sign and complete magnitude, including the i64 minimum value.",
        example: "group_decimal_digits(value, separator)",
        requires: &[],
        aliases: &["group decimal digits"],
    }
    "data.word_wrap_scalar_count@0.1.0" => "word_wrap_scalar_count.rs" {
        binding: stringify!(use app_components::word_wrap_scalar_count::word_wrap_scalar_count;),
        interface: "word_wrap_scalar_count(text: &str, width: std::num::NonZeroUsize) -> Option<Vec<String>>",
        name: "Word wrap scalar count",
        purpose: "Wrap whitespace-delimited words to a requested Unicode scalar width.",
        assumption: "Collapses whitespace into single interword spaces; words longer than the width are rejected.",
        example: "word_wrap_scalar_count(&text, width)",
        requires: &[],
        aliases: &["word wrap scalar count"],
    }
    "data.normalize_newlines@0.1.0" => "normalize_newlines.rs" {
        binding: stringify!(use app_components::normalize_newlines::normalize_newlines;),
        interface: "normalize_newlines(text: &str) -> String",
        name: "Normalize newlines",
        purpose: "Normalize CRLF, bare CR and LF line terminators to a single LF convention.",
        assumption: "Preserves all nonterminator characters and the number of logical terminators.",
        example: "normalize_newlines(&text)",
        requires: &[],
        aliases: &["normalize newlines"],
    }
    "data.tokenize_quoted_fields@0.1.0" => "tokenize_quoted_fields.rs" {
        binding: stringify!(use app_components::tokenize_quoted_fields::tokenize_quoted_fields;),
        interface: "tokenize_quoted_fields(text: &str) -> Option<Vec<String>>",
        name: "Tokenize quoted fields",
        purpose: "Split whitespace-separated fields with double-quoted fragments and backslash escapes.",
        assumption: "Backslash quotes the next scalar anywhere; adjacent fragments join one field; unclosed quotes or dangling backslash are invalid.",
        example: "tokenize_quoted_fields(&text)",
        requires: &[],
        aliases: &["tokenize quoted fields"],
    }
    "data.balanced_delimiters@0.1.0" => "balanced_delimiters.rs" {
        binding: stringify!(use app_components::balanced_delimiters::balanced_delimiters;),
        interface: "balanced_delimiters(text: &str, pairs: &[(char, char)]) -> Option<bool>",
        name: "Balanced delimiters",
        purpose: "Validate nested delimiters against caller-configured opening and closing pairs.",
        assumption: "All opening and closing scalars must be distinct; non-delimiter characters are ignored.",
        example: "balanced_delimiters(&text, &pairs)",
        requires: &[],
        aliases: &["balanced delimiters"],
    }
    "data.parse_grouped_decimal@0.1.0" => "parse_grouped_decimal.rs" {
        binding: stringify!(use app_components::parse_grouped_decimal::parse_grouped_decimal;),
        interface: "parse_grouped_decimal(text: &str, separator: char) -> Option<i64>",
        name: "Parse grouped decimal",
        purpose: "Parse a signed decimal integer with optional strict three-digit grouping.",
        assumption: "Leading minus is accepted, plus is rejected; a separator may not be a digit or sign; grouped fields after the first have exactly three ASCII digits.",
        example: "parse_grouped_decimal(&text, separator)",
        requires: &[],
        aliases: &["parse grouped decimal"],
    }
}
