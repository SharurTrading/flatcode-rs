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
}
