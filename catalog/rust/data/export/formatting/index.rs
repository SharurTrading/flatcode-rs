modules! {
    "data.export_schema@0.1.0" => "export_schema.rs" {
        binding: stringify!(use app_components::export_schema::ExportSchema;),
        interface: "ExportSchema::new(columns: &[ExportColumn]) -> Result<Self,ExportSchemaError>; header() -> Vec<&str>, format_row(row: &[CellValue]) -> Result<Vec<String>, ExportRowError>",
        name: "Typed output schema",
        purpose: "Validate unique output column names and format complete typed rows with all column issues.",
        assumption: "Rows must match schema width, kinds and null policy. Unsupported decimal scales rejected.",
        example: "Prepare a header and format output rows before encoding into CSV.",
        requires: &["data.format_typed_cell@0.1.0", "data.header_index@0.1.0", "data.parse_cell@0.1.0"],
        aliases: &[
            "export schema",
            "typed export columns",
            "row formatting",
            "output validation",
        ],
    }
    "data.format_typed_cell@0.1.0" => "format_typed_cell.rs" {
        binding: stringify!(use app_components::format_typed_cell::format_typed_cell;),
        interface: "format_typed_cell(value: &CellValue, kind: CellType, nullable: bool) -> Result<String,CellFormatError>",
        name: "Canonical typed cell formatting",
        purpose: "Format a typed value under its declared type and null policy, rejecting incompatible or non-round-trippable values.",
        assumption: "Exact scale must match. Null requires nullable; empty text would not preserve its variant.",
        example: "Export typed decimals, booleans and integer fields as canonical text.",
        requires: &["data.parse_cell@0.1.0", "data.scaled_decimal@0.1.0"],
        aliases: &[
            "typed cell export",
            "format typed value",
            "canonical data formatting",
            "round trip cell",
        ],
    }
    "data.formula_text@0.1.0" => "formula_text.rs" {
        binding: stringify!(use app_components::formula_text::formula_text;),
        interface: "formula_text(text: &str) -> Cow<'_,str>",
        name: "Spreadsheet literal text encoding",
        purpose: "Prefix an apostrophe to text with formula-like markers or leading control delimiters under a literal-text convention.",
        assumption: "Only for consumers honoring an apostrophe literal convention; output bytes change and behavior is consumer-dependent.",
        example: "Encode an untrusted text field explicitly before exporting to a compatible spreadsheet.",
        requires: &[],
        aliases: &[
            "spreadsheet text",
            "literal cell",
            "formula escaping",
            "spreadsheet csv text",
        ],
    }
    "data.json_lines_escape@0.1.0" => "json_lines_escape.rs" {
        binding: stringify!(use app_components::json_lines_escape::write_ndjson_line;),
        interface: "write_json_string(out: &mut String, value: &str, max_bytes: usize) -> Result<usize, JsonLineError>; write_ndjson_line(out: &mut String, fields: &[(&str, &str)], max_bytes: usize) -> Result<usize, JsonLineError>",
        name: "RFC 8259 JSON Lines writer",
        purpose: "Escape RFC 8259 JSON strings and append flat key-value NDJSON lines under an explicit UTF-8 byte budget without partial line leakage.",
        assumption: "Budget applies to the single encoded string or line in UTF-8 bytes. Non-control UTF-8 scalars emit verbatim; caller ensures unique keys.",
        example: "Stream escaped key-value records into an NDJSON output buffer with a strict line byte cap.",
        requires: &[],
        aliases: &[
            "ndjson writer",
            "json lines escape",
            "rfc 8259 escaping",
            "utf8 byte budget",
        ],
    }
    "data.markdown_table_format@0.1.0" => "markdown_table_format.rs" {
        binding: stringify!(use app_components::markdown_table_format::format_markdown_table;),
        interface: "format_markdown_table(headers: &[&str], alignments: &[ColumnAlign], rows: &[&[&str]]) -> Result<String, MarkdownTableError>",
        name: "Aligned Markdown table formatter",
        purpose: "Format aligned Markdown tables with Left, Center, and Right alignment, pipe and newline escaping, and UTF-8 scalar width padding.",
        assumption: "Pipes escape to \\| and line breaks to <br>. Minimum column width is 3 for valid GFM separator cells; no trailing newline appended.",
        example: "Render CLI diagnostic summaries as aligned Markdown tables.",
        requires: &[],
        aliases: &[
            "markdown table",
            "gfm table format",
            "column alignment padding",
            "escape pipe newline",
        ],
    }
}
