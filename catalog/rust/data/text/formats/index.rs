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
}
