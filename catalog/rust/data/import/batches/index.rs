modules! {
    "data.import_batch@0.1.0" => "import_batch.rs" {
        binding: stringify!(use app_components::import_batch::import_batch;),
        interface: "import_batch(import: &mut CsvImport<impl BufRead>, limit: NonZeroUsize) -> ImportBatch",
        name: "Typed import batches with diagnostics",
        purpose: "Collect accepted typed rows and rejected numbered rows in a bounded page with explicit terminal status.",
        assumption: "Page count covers accepted and rejected input records; fatal read errors remain visible.",
        example: "Import rows in batches while retaining per-row validation issues.",
        requires: &["data.csv_import@0.1.0", "data.parse_cell@0.1.0", "data.csv_dialect@0.1.0", "data.csv_limits@0.1.0", "data.csv_reader@0.1.0", "data.header_mapping@0.1.0", "data.import_plan@0.1.0"],
        aliases: &[
            "batch csv import",
            "import diagnostics",
            "valid invalid rows",
            "partial import errors",
        ],
    }
}
