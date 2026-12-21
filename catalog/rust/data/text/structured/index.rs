modules! {
    "data.byte_line_column@0.1.0" => "byte_line_column.rs" {
        binding: stringify!(use app_components::byte_line_column::byte_line_column;),
        interface: "byte_line_column(text: &str, offset: usize) -> Option<(usize, usize)>",
        name: "UTF-8 offset to line and column",
        purpose: "Map a valid UTF-8 byte offset to a zero-based line and Unicode scalar column.",
        assumption: "LF terminates a line; CR counts as a scalar; offsets must be UTF-8 boundaries.",
        example: "byte_line_column(source, offset)",
        requires: &[],
        aliases: &["diagnostic position", "byte to source location"],
    }
    "data.line_column_byte@0.1.0" => "line_column_byte.rs" {
        binding: stringify!(use app_components::line_column_byte::line_column_byte;),
        interface: "line_column_byte(text: &str, line: usize, column: usize) -> Option<usize>",
        name: "Line and column to UTF-8 offset",
        purpose: "Map a zero-based line and Unicode scalar column to a UTF-8 byte offset.",
        assumption: "LF terminates lines; the end-of-line column is valid; CR counts as a scalar.",
        example: "line_column_byte(source, line, column)",
        requires: &[],
        aliases: &["editor coordinate to byte"],
    }
    "data.utf16_offset_to_byte@0.1.0" => "utf16_offset_to_byte.rs" {
        binding: stringify!(use app_components::utf16_offset_to_byte::utf16_offset_to_byte;),
        interface: "utf16_offset_to_byte(text: &str, utf16_units: usize) -> Option<usize>",
        name: "UTF-16 position to UTF-8 offset",
        purpose: "Convert a UTF-16 code-unit boundary into a Rust UTF-8 byte boundary.",
        assumption: "Rejects positions inside a surrogate pair and offsets past the string.",
        example: "utf16_offset_to_byte(line, units)",
        requires: &[],
        aliases: &["UTF-16 code units", "LSP character offset"],
    }
}
