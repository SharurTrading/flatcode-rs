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
    "data.split_escaped_delimiter@0.1.0" => "split_escaped_delimiter.rs" {
        binding: stringify!(use app_components::split_escaped_delimiter::split_escaped_delimiter;),
        interface: "split_escaped_delimiter(input: &str, delimiter: char, escape: char) -> Option<Vec<String>>",
        name: "Split escaped delimiter",
        purpose: "Split text at delimiters that are not escaped, removing escape markers.",
        assumption: "Escape quotes the next character; delimiter and escape must differ; trailing escape is malformed.",
        example: "split_escaped_delimiter(&input, delimiter, escape)",
        requires: &[],
        aliases: &["split escaped delimiter"],
    }
    "data.escaped_join@0.1.0" => "escaped_join.rs" {
        binding: stringify!(use app_components::escaped_join::escaped_join;),
        interface: "escaped_join(fields: &[&str], delimiter: char, escape: char) -> Option<String>",
        name: "Escaped join",
        purpose: "Join nonempty collections of fields while escaping literal separators and escape markers.",
        assumption: "Delimiter and escape must differ; empty field collection is rejected because it is ambiguous with one empty field.",
        example: "escaped_join(&fields, delimiter, escape)",
        requires: &[],
        aliases: &["escaped join"],
    }
    "data.common_indentation@0.1.0" => "common_indentation.rs" {
        binding: stringify!(use app_components::common_indentation::common_indentation;),
        interface: "common_indentation(lines: &[&str]) -> usize",
        name: "Common indentation",
        purpose: "Find the smallest indentation in spaces among nonblank lines.",
        assumption: "Indentation consists of ASCII spaces; tabs count as content; whitespace-only lines are ignored.",
        example: "common_indentation(&lines)",
        requires: &[],
        aliases: &["common indentation"],
    }
    "data.indent_nonempty_lines@0.1.0" => "indent_nonempty_lines.rs" {
        binding: stringify!(use app_components::indent_nonempty_lines::indent_nonempty_lines;),
        interface: "indent_nonempty_lines(text: &str, indentation: &str) -> String",
        name: "Indent nonempty lines",
        purpose: "Prefix every nonempty logical line while preserving line terminators.",
        assumption: "LF and CRLF are supported; a bare CR remains ordinary data.",
        example: "indent_nonempty_lines(&text, &indentation)",
        requires: &[],
        aliases: &["indent nonempty lines"],
    }
    "data.case_style_words@0.1.0" => "case_style_words.rs" {
        binding: stringify!(use app_components::case_style_words::case_style_words;),
        interface: "case_style_words(text: &str) -> Vec<&str>",
        name: "Case style words",
        purpose: "Segment ASCII identifier words at separators, digit boundaries and embedded capitalization.",
        assumption: "Case boundaries use ASCII letters; transitions into or out of ASCII digits always split words. Acronym boundaries split before the last ASCII capital followed by lowercase.",
        example: "case_style_words(&text)",
        requires: &[],
        aliases: &["case style words"],
    }
    "data.truncate_utf8_bytes@0.1.0" => "truncate_utf8_bytes.rs" {
        binding: stringify!(use app_components::truncate_utf8_bytes::truncate_utf8_bytes;),
        interface: "truncate_utf8_bytes(text: &str, budget: usize) -> &str",
        name: "Truncate UTF-8 bytes",
        purpose: "Return the longest UTF-8 prefix not exceeding a byte budget.",
        assumption: "Truncation is on scalar boundaries and may split a grapheme cluster.",
        example: "truncate_utf8_bytes(&text, budget)",
        requires: &[],
        aliases: &["truncate utf8 bytes"],
    }
    "data.common_utf8_prefix@0.1.0" => "common_utf8_prefix.rs" {
        binding: stringify!(use app_components::common_utf8_prefix::common_utf8_prefix;),
        interface: "common_utf8_prefix<'a>(left: &'a str, right: &str) -> &'a str",
        name: "Common UTF-8 prefix",
        purpose: "Return a shared text prefix consisting only of complete matching scalars.",
        assumption: "Comparison is case-sensitive and performs no Unicode normalization.",
        example: "common_utf8_prefix(&left, &right)",
        requires: &[],
        aliases: &["common utf8 prefix"],
    }
    "data.common_utf8_suffix@0.1.0" => "common_utf8_suffix.rs" {
        binding: stringify!(use app_components::common_utf8_suffix::common_utf8_suffix;),
        interface: "common_utf8_suffix<'a>(left: &'a str, right: &str) -> &'a str",
        name: "Common UTF-8 suffix",
        purpose: "Return a shared text suffix consisting only of complete matching scalars.",
        assumption: "Comparison is exact and case-sensitive without normalization.",
        example: "common_utf8_suffix(&left, &right)",
        requires: &[],
        aliases: &["common utf8 suffix"],
    }
    "data.truncate_middle_utf8@0.1.0" => "truncate_middle_utf8.rs" {
        binding: stringify!(use app_components::truncate_middle_utf8::truncate_middle_utf8;),
        interface: "truncate_middle_utf8(text: &str, byte_budget: usize) -> String",
        name: "Truncate middle UTF-8",
        purpose: "Shorten long text with an ellipsis between two UTF-8-safe fragments.",
        assumption: "Uses ASCII three-dot marker; budgets below three produce empty output when truncation is necessary.",
        example: "truncate_middle_utf8(&text, byte_budget)",
        requires: &[],
        aliases: &["truncate middle utf8"],
    }
    "data.parse_key_value_lines@0.1.0" => "parse_key_value_lines.rs" {
        binding: stringify!(use app_components::parse_key_value_lines::parse_key_value_lines;),
        interface: "parse_key_value_lines(text: &str, separator: char) -> Option<std::collections::BTreeMap<&str, &str>>",
        name: "Parse key value lines",
        purpose: "Read a unique-key map from nonblank line-oriented key-value settings.",
        assumption: "Lines split at the first separator; key and value outer whitespace is trimmed; empty and repeated keys are rejected.",
        example: "parse_key_value_lines(&text, separator)",
        requires: &[],
        aliases: &["parse key value lines"],
    }
    "data.strip_common_space_indentation@0.1.0" => "strip_common_space_indentation.rs" {
        binding: stringify!(use app_components::strip_common_space_indentation::strip_common_space_indentation;),
        interface: "strip_common_space_indentation<'a>(lines: &[&'a str]) -> Vec<&'a str>",
        name: "Strip common space indentation",
        purpose: "Remove the common ASCII-space indentation from nonblank lines while preserving borrowed views.",
        assumption: "Blank lines are normalized to empty; tabs are treated as content, not expanded.",
        example: "strip_common_space_indentation(&lines)",
        requires: &["data.common_indentation@0.1.0"],
        aliases: &["strip common space indentation"],
    }
}
