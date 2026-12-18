modules! {
    "data.header_index@0.1.0" => "header_index.rs" {
        binding: stringify!(use app_components::header_index::HeaderIndex;),
        interface: "HeaderIndex::new(names: &[&str]) -> Result<Self,HeaderIndexError>; column(name), width()",
        name: "Validated header index",
        purpose: "Build exact name-to-position mapping while rejecting duplicate and empty headers.",
        assumption: "No trimming or case normalization. Names are nonempty and case-sensitive.",
        example: "Validate incoming header before selecting columns.",
        requires: &[],
        aliases: &[
            "csv header",
            "duplicate header",
            "header positions",
            "column name index",
        ],
    }
    "data.header_mapping@0.1.0" => "header_mapping.rs" {
        binding: stringify!(use app_components::header_mapping::HeaderMapping;),
        interface: "HeaderMapping::new(index, requests: &[HeaderRequest], unknown: UnknownColumns) -> Result<Self,HeaderMappingError>; project(row: &[T]) -> Result<Vec<Option<&T>>, HeaderMappingError>",
        name: "Alias-aware header mapping",
        purpose: "Resolve canonical names and aliases to input positions and project exact-width rows into schema order.",
        assumption: "Only one match per requested column; shared inputs and ambiguous aliases rejected. Missing optional columns use None.",
        example: "Map a source header surname into destination name and reject ragged rows.",
        requires: &["data.header_index@0.1.0"],
        aliases: &[
            "column mapping",
            "import aliases",
            "header matching",
            "row width validation",
            "schema projection",
        ],
    }
    "data.import_plan@0.1.0" => "import_plan.rs" {
        binding: stringify!(use app_components::import_plan::ImportPlan;),
        interface: "ImportPlan::new(headers: &[&str], columns: &[ImportColumn], unknown: UnknownColumns) -> Result<Self,ImportPlanError>; parse_row(row: &[&str]) -> Result<Vec<CellValue>,ImportRowError>",
        name: "Prepared typed import plan",
        purpose: "Compile header aliases and types once, then parse rows under the fixed schema and aggregate conversion issues.",
        assumption: "Rows must match original source width; nullable missing columns yield null. Caller supplies business validation.",
        example: "Prepare a file's source header against declared typed destination columns.",
        requires: &["data.header_index@0.1.0", "data.header_mapping@0.1.0", "data.parse_cell@0.1.0"],
        aliases: &[
            "typed import mapping",
            "validate row schema",
            "import plan",
            "column diagnostics",
            "prepare csv import",
        ],
    }
    "data.normalize_headers@0.1.0" => "normalize_headers.rs" {
        binding: stringify!(use app_components::normalize_headers::normalize_headers;),
        interface: "normalize_headers(names: &[&str]) -> Result<Vec<String>,HeaderIndexError>",
        name: "Explicit header normalization",
        purpose: "Apply ASCII whitespace trimming and case folding with collision validation.",
        assumption: "Unicode case and surrounding non-ASCII whitespace are unchanged. Result must contain unique nonempty names.",
        example: "Normalize headers from files with inconsistent ASCII casing.",
        requires: &["data.header_index@0.1.0"],
        aliases: &[
            "header cleanup",
            "case insensitive headers",
            "normalize column names",
            "header collision",
        ],
    }
    "data.reconcile_rows@0.1.0" => "reconcile_rows.rs" {
        binding: stringify!(use app_components::reconcile_rows::reconcile_rows;),
        interface: "reconcile_rows(existing: &[T], incoming: &[T], key) -> Result<RowReconciliation<T>,ReconcileError>",
        name: "Keyed import reconciliation",
        purpose: "Plan inserts, updates, unchanged and missing records by comparing unique keys and values.",
        assumption: "Reject duplicate keys in either data set. Missing records are reported for caller decision.",
        example: "Review proposed changes before applying a data import.",
        requires: &[],
        aliases: &[
            "upsert plan",
            "reconcile imported records",
            "import changes",
            "insert update unchanged",
            "import preview diff",
        ],
    }
}
