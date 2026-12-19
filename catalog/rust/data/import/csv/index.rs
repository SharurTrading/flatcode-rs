modules! {
    "data.csv_dialect@0.1.0" => "csv_dialect.rs" {
        binding: stringify!(use app_components::csv_dialect::CsvDialect;),
        interface: "CsvDialect::new(delimiter: u8, ending: CsvLineEnding) -> Option<Self>; delimiter(), terminator()",
        name: "CSV dialect settings",
        purpose: "Validate delimiter settings and share escaping and output terminator conventions.",
        assumption: "Quotes are ASCII double quotes, delimiters are ASCII printable excluding quotes or horizontal tab. Read accepts LF and CRLF.",
        example: "Use comma and CRLF for default output, or explicitly select tab and LF.",
        requires: &[],
        aliases: &[
            "csv dialect",
            "tsv delimiter",
            "semicolon separated",
            "record terminator",
        ],
    }
    "data.csv_import@0.1.0" => "csv_import.rs" {
        binding: stringify!(use app_components::csv_import::CsvImport;),
        interface: "CsvImport<R: BufRead>::open(reader: CsvReader<R>, columns: &[ImportColumn], unknown: UnknownColumns, strip_bom: bool) -> Result<Self,CsvImportError>; next_row() -> Result<Option<ImportedRow>,CsvImportError>",
        name: "Streaming typed CSV import",
        purpose: "Compose bounded logical record parsing, UTF-8 validation, header planning and typed conversion with numbered row diagnostics.",
        assumption: "First logical record is header; optional BOM removal only there. Malformed CSV stops; row-local conversion errors continue.",
        example: "Stream a typed delimited file and report invalid row numbers.",
        requires: &["data.csv_reader@0.1.0", "data.header_mapping@0.1.0", "data.import_plan@0.1.0", "data.parse_cell@0.1.0", "data.utf8_row@0.1.0", "data.csv_dialect@0.1.0", "data.csv_limits@0.1.0"],
        aliases: &[
            "csv data import",
            "typed csv importer",
            "row validation",
            "header schema import",
            "offline file import",
        ],
    }
    "data.csv_limits@0.1.0" => "csv_limits.rs" {
        binding: stringify!(use app_components::csv_limits::CsvLimits;),
        interface: "CsvLimits { record_bytes, field_bytes, fields }; check(wire_bytes, field_count, largest_field) -> Result<(),CsvLimitError>",
        name: "CSV resource bounds",
        purpose: "Apply consistent encoded record, decoded field and field-count size bounds.",
        assumption: "Positive bounds; record length includes terminator when present.",
        example: "Bound decoded fields and complete encoded records during import and export.",
        requires: &[],
        aliases: &[
            "csv limits",
            "import size bounds",
            "maximum columns",
            "field length limit",
        ],
    }
    "data.csv_page@0.1.0" => "csv_page.rs" {
        binding: stringify!(use app_components::csv_page::csv_page;),
        interface: "csv_page(reader: &mut CsvReader<impl BufRead>, limit: NonZeroUsize) -> CsvPage",
        name: "Bounded CSV record page",
        purpose: "Batch a limited number of complete records and preserve accepted prefix when input fails.",
        assumption: "Page limit counts logical records. Terminal end distinguishes limit, EOF and failure.",
        example: "Read bounded pages for display or batch processing.",
        requires: &["data.csv_reader@0.1.0", "data.csv_dialect@0.1.0", "data.csv_limits@0.1.0"],
        aliases: &[
            "csv batch reader",
            "page csv",
            "import preview",
            "partial read failure",
        ],
    }
    "data.csv_reader@0.1.0" => "csv_reader.rs" {
        binding: stringify!(use app_components::csv_reader::CsvReader;),
        interface: "CsvReader<R: BufRead>::new(reader,dialect,limits); read_record() -> Result<Option<Vec<Vec<u8>>>, CsvReadError>",
        name: "Bounded streaming CSV reader",
        purpose: "Parse complete logical CSV records with quoted delimiters, escaped double quotes, multiline cells and explicit error handling.",
        assumption: "Strict quoting, LF or CRLF, no bare CR outside quotes, byte fields, no implicit trimming. Stops after error.",
        example: "Read a potentially large delimited file record by record.",
        requires: &["data.csv_dialect@0.1.0", "data.csv_limits@0.1.0"],
        aliases: &[
            "streaming csv parser",
            "parse csv byte stream",
            "quoted csv records",
            "read csv",
            "quoted fields",
            "multiline csv",
            "parse delimited file",
        ],
    }
}
