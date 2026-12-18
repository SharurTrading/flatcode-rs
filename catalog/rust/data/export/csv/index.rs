modules! {
    "data.csv_export@0.1.0" => "csv_export.rs" {
        binding: stringify!(use app_components::csv_export::csv_export;),
        interface: "csv_export(writer: &mut CsvWriter<impl Write>, schema: &ExportSchema, rows: impl IntoIterator<Item=&[CellValue]>) -> Result<usize,CsvExportFailure>",
        name: "Streaming typed CSV export",
        purpose: "Write a validated schema header and typed data rows, flush and report exact completed row count on failure.",
        assumption: "Output may contain a partial final row or buffered completed writes after I/O error. Caller owns destination recovery.",
        example: "Export a typed table using an explicit dialect, reporting failure progress.",
        requires: &["data.csv_writer@0.1.0", "data.export_schema@0.1.0", "data.parse_cell@0.1.0", "data.csv_dialect@0.1.0", "data.csv_limits@0.1.0"],
        aliases: &[
            "typed csv export",
            "export table",
            "write csv file",
            "csv export progress",
            "format table",
        ],
    }
    "data.csv_writer@0.1.0" => "csv_writer.rs" {
        binding: stringify!(use app_components::csv_writer::CsvWriter;),
        interface: "CsvWriter<W: Write>::new(writer,dialect,limits); write_record(fields), flush(), into_inner()",
        name: "Fail-closed CSV stream writer",
        purpose: "Validate entire records before writing and stop after uncertain I/O failures.",
        assumption: "Encoding failures permit retry; I/O failures stop writer. Flush does not promise file durability.",
        example: "Stream a sequence of escaped records into a file or buffer.",
        requires: &["data.csv_dialect@0.1.0", "data.csv_limits@0.1.0", "data.encode_csv_record@0.1.0"],
        aliases: &[
            "stream csv output",
            "csv writer",
            "write failure handling",
            "delimited export",
        ],
    }
    "data.encode_csv_record@0.1.0" => "encode_csv_record.rs" {
        binding: stringify!(use app_components::encode_csv_record::encode_csv_record;),
        interface: "encode_csv_record(fields: &[impl AsRef<[u8]>], dialect: CsvDialect, limits: CsvLimits) -> Result<Vec<u8>,CsvEncodeError>",
        name: "Bounded CSV row encoding",
        purpose: "Quote delimiter, quote and newline containing fields with correct escaping and enforce size limits.",
        assumption: "Byte-oriented fields. Zero fields are rejected; terminator is included in wire bound.",
        example: "Serialize a row containing separators and embedded line breaks.",
        requires: &["data.csv_dialect@0.1.0", "data.csv_limits@0.1.0", "data.csv_reader@0.1.0"],
        aliases: &[
            "csv quote escaping",
            "serialize csv row",
            "write delimited records",
            "format csv cells",
        ],
    }
}
