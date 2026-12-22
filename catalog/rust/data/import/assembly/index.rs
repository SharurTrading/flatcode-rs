modules! {
    "data.column_projection@0.1.0" => "column_projection.rs" {
        binding: stringify!(use app_components::column_projection::ColumnProjection;),
        interface: "ColumnProjection::new(width,columns)->Result<Self,ProjectionError>; project(row)->Result<Vec<&T>,ProjectionError>",
        name: "Checked column projection",
        purpose: "Prepare a unique ordered list of selected source columns and project rows without dropping missing cells.",
        assumption: "Columns are zero-based and within declared width; each row must have the declared width.",
        example: "Select and reorder import columns by a reviewed plan.",
        requires: &[],
        aliases: &["select columns", "reorder cells"],
    }
    "data.column_alignment@0.1.0" => "column_alignment.rs" {
        binding: stringify!(use app_components::column_alignment::ColumnAlignment;),
        interface: "ColumnAlignment::new(source,destination)->Result<Self,AlignmentError>; reorder(row), unused_sources()",
        name: "Name-based schema alignment",
        purpose: "Align incoming rows to a destination schema while surfacing unused source columns.",
        assumption: "Both schemas nonempty, with unique nonempty names; required destination columns absent from source fail planning.",
        example: "Combine same-schema tables from sources with different ordering.",
        requires: &["data.column_projection@0.1.0", "data.header_index@0.1.0"],
        aliases: &["align schemas", "schema reorder"],
    }
    "data.fill_merged_cells@0.1.0" => "fill_merged_cells.rs" {
        binding: stringify!(use app_components::fill_merged_cells::fill_merged_cells;),
        interface: "fill_merged_cells(rows:&[(bool,Option<T>)])->Result<Vec<&T>,FillError>",
        name: "Grouped cell carry-forward",
        purpose: "Fill missing header fields only inside caller-declared groups; report a missing first value rather than borrowing from a prior group.",
        assumption: "Caller provides group starts and optional values. First row must begin a group.",
        example: "Expand visually merged spreadsheet category cells.",
        requires: &[],
        aliases: &["fill down", "merged spreadsheet cells"],
    }
    "data.import_row_numbers@0.1.0" => "import_row_numbers.rs" {
        binding: stringify!(use app_components::import_row_numbers::import_row_numbers;),
        interface: "import_row_numbers(start:u64,rows:&[T])->Result<Vec<(u64,&T)>,NumberOverflow>",
        name: "Offset-preserving row numbering",
        purpose: "Attach logical record coordinates to a batch and fail if the final number cannot be represented.",
        assumption: "Start is caller-provided record number; each row advances by one, including blank rows.",
        example: "Keep original row diagnostics after chunked reading.",
        requires: &[],
        aliases: &["number import records", "logical record coordinates"],
    }
    "data.ordered_import_pages@0.1.0" => "ordered_import_pages.rs" {
        binding: stringify!(use app_components::ordered_import_pages::ordered_import_pages;),
        interface: "ordered_import_pages(start:u64,pages:&[(u64,Vec<T>)])->Result<Vec<&T>,PageAssemblyError>",
        name: "Contiguous numbered import assembly",
        purpose: "Verify that supplied pages are contiguous from the starting coordinate without overlap or internal omissions.",
        assumption: "Pages must be in input order; every page declares its first logical record; empty pages rejected.",
        example: "Assemble numbered page results before validating a full import.",
        requires: &["data.import_row_numbers@0.1.0"],
        aliases: &["assemble import chunks", "validate contiguous pages"],
    }
    "data.import_row_audit@0.1.0" => "import_row_audit.rs" {
        binding: stringify!(use app_components::import_row_audit::import_row_audit;),
        interface: "import_row_audit(start:u64,rows:&[T],convert)->Result<RowAudit<V,E>,NumberOverflow>",
        name: "Logical import row audit",
        purpose: "Collect accepted and rejected results with stable logical record numbers; no conversion is silently skipped.",
        assumption: "Converter runs once per row; numbering checked before invoking any converter.",
        example: "Parse a numbered import chunk while retaining all rejections.",
        requires: &["data.import_row_numbers@0.1.0"],
        aliases: &["row conversion audit", "accepted rejected rows"],
    }
    "data.merge_import_audits@0.1.0" => "merge_import_audits.rs" {
        binding: stringify!(use app_components::merge_import_audits::merge_import_audits;),
        interface: "merge_import_audits(first:u64,last:u64,audits:Vec<RowAudit<V,E>>)->Result<RowAudit<V,E>,AuditMergeError>",
        name: "Ordered import audit merge",
        purpose: "Merge accepted and rejected records from independent workers and verify exact promised numbering.",
        assumption: "Workers can finish unordered; every expected record must occur exactly once; numbers outside span rejected.",
        example: "Detect missing and repeated records when parallel import processing completes.",
        requires: &["data.import_row_audit@0.1.0", "data.sequence_holes@0.1.0"],
        aliases: &["merge worker imports", "verify complete audit"],
    }
    "data.validated_column_projection@0.1.0" => "validated_column_projection.rs" {
        binding: stringify!(use app_components::validated_column_projection::ValidatedColumnProjection;),
        interface: "ValidatedColumnProjection<'a>::new(width,indexes:&'a[usize])->Result<Self,InvalidColumn>, project(row:&[T])->Result<impl Iterator<Item=&T>,RowWidth>",
        name: "Validated column projection",
        purpose: "Validate a requested column projection once and reuse it across exact-width borrowed rows.",
        assumption: "Column positions must be within configured schema width; repeated output columns are explicitly permitted and preserve requested order.",
        example: "ValidatedColumnProjection::new(width, &indexes)",
        requires: &[],
        aliases: &["validated column projection"],
    }
    "data.chunked_import_cursor@0.1.0" => "chunked_import_cursor.rs" {
        binding: stringify!(use app_components::chunked_import_cursor::ChunkedImportCursor;),
        interface: "ChunkedImportCursor::new(start_row: u64, max_chunk_size: NonZeroUsize); push_chunk(chunk, validate) -> Result<ChunkOutcome, ChunkCursorError>; accepted(), quarantined(), next_row()",
        name: "Resumable chunked import cursor",
        purpose: "Accumulate accepted and quarantined rows with global logical row numbers and an exact stop coordinate across bounded batches.",
        assumption: "Oversized chunks and overflowing row numbers fail before invoking the validator or mutating cursor state. Processing row u64::MAX sets next_row to None.",
        example: "Process a large import in fixed-size chunks and resume later from next_row().",
        requires: &["data.import_row_numbers@0.1.0"],
        aliases: &[
            "resumable import",
            "chunked cursor",
            "quarantined rows",
            "global row coordinate",
        ],
    }
    "data.duplicate_cluster_union@0.1.0" => "duplicate_cluster_union.rs" {
        binding: stringify!(use app_components::duplicate_cluster_union::duplicate_cluster_union;),
        interface: "duplicate_cluster_union<K: Ord + Clone>(nodes: &[K], links: &[(K, K)]) -> BTreeMap<K, Vec<K>>",
        name: "Duplicate cluster union-find",
        purpose: "Cluster entities connected by pairwise duplicate links using iterative union-find and emit sorted clusters keyed by minimum member ID.",
        assumption: "Link endpoints not listed in nodes are included automatically. Self-links and repeated links are idempotent.",
        example: "Group duplicate customer records linked by shared email or phone matches.",
        requires: &[],
        aliases: &[
            "duplicate clustering",
            "entity clustering",
            "deduplication clusters",
            "connected components",
        ],
    }
}
