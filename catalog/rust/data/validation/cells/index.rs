modules! {
    "data.parse_cell@0.1.0" => "parse_cell.rs" {
        binding: stringify!(use app_components::parse_cell::parse_cell;),
        interface: "parse_cell(input: Option<&str>, kind: CellType, nullable: bool) -> Result<CellValue,CellError>",
        name: "Typed import cell conversion",
        purpose: "Convert cells into explicit text, signed, unsigned, boolean or exact decimal values with null policy.",
        assumption: "Empty or missing nullable cells become Null; required rejects both. No trimming; booleans exactly true or false.",
        example: "Parse individual cells under the destination column schema.",
        requires: &["data.scaled_decimal@0.1.0"],
        aliases: &[
            "typed cell",
            "parse import field",
            "nullable column",
            "numeric conversion",
            "boolean parsing",
        ],
    }
    "data.scaled_decimal@0.1.0" => "scaled_decimal.rs" {
        binding: stringify!(use app_components::scaled_decimal::parse_scaled_decimal;),
        interface: "parse_scaled_decimal(text: &str, scale: u8) -> Result<i128,DecimalError>; format_scaled_decimal(units: i128, scale: u8) -> Result<String,DecimalError>",
        name: "Exact scaled decimal conversion",
        purpose: "Convert between exact decimal text and scaled integer units, rejecting malformed input, excess precision and overflow.",
        assumption: "Scale 0 through 38, integer part required, optional signed fractional decimal, no exponents or rounding.",
        example: "Import and export decimal amounts at a declared fixed scale.",
        requires: &[],
        aliases: &[
            "fixed scale decimal",
            "parse decimal string",
            "exact numeric import",
            "format decimal",
            "scaled integer",
        ],
    }
    "data.text_constraints@0.1.0" => "text_constraints.rs" {
        binding: stringify!(use app_components::text_constraints::TextConstraints;),
        interface: "TextConstraints::new(min: usize,max: usize,allow_controls: bool) -> Result<Self,InvalidTextBounds>; check(text) -> Vec<TextIssue>",
        name: "Explicit text field constraints",
        purpose: "Validate inclusive Unicode scalar-count bounds and optional control-character exclusion with byte-offset diagnostics.",
        assumption: "Counts Unicode scalar values, not graphemes or bytes. Reports every disallowed control.",
        example: "Validate imported free-text cells against declared length and character rules.",
        requires: &[],
        aliases: &[
            "text validation",
            "character limit",
            "control character validation",
            "field length validation",
        ],
    }
    "data.utf8_row@0.1.0" => "utf8_row.rs" {
        binding: stringify!(use app_components::utf8_row::utf8_row;),
        interface: "utf8_row(fields: &[Vec<u8>]) -> Result<Vec<&str>,Vec<Utf8CellError>>",
        name: "Validate UTF-8 cells",
        purpose: "Validate all byte fields and report every invalid column and byte offset.",
        assumption: "No lossy decoding or implicit BOM removal; empty bytes are valid text.",
        example: "Convert decoded CSV byte fields into validated text.",
        requires: &[],
        aliases: &[
            "utf8 validation",
            "encoding error",
            "invalid byte cells",
            "decode csv text",
        ],
    }
}
