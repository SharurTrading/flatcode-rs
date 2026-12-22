modules! {
    "data.column_profile@0.1.0" => "column_profile.rs" {
        binding: stringify!(use app_components::column_profile::column_profile;),
        interface: "column_profile(rows: &[Vec<String>], width: usize) -> Result<Vec<ColumnProfile>,ProfileWidthError>",
        name: "Import column completeness profile",
        purpose: "Count populated, blank and missing cells per declared column and measure maximum UTF-8 byte length.",
        assumption: "Ragged short rows allowed for profiling; undeclared extra columns rejected.",
        example: "Inspect completeness and field sizes before choosing an import schema.",
        requires: &[],
        aliases: &[
            "data profiling",
            "column statistics",
            "missing cells",
            "blank fields",
            "import preview",
        ],
    }
    "data.compound_duplicates@0.1.0" => "compound_duplicates.rs" {
        binding: stringify!(use app_components::compound_duplicates::compound_duplicates;),
        interface: "compound_duplicates(rows: &[Vec<CellValue>], columns: &[usize], nulls: NullKeys) -> Result<Vec<Vec<usize>>,CompoundKeyError>",
        name: "Compound typed key duplicate validation",
        purpose: "Find repeated compound keys with explicit null policy and validated column selection.",
        assumption: "Equality is exact typed value (including decimal scale); zero-based indexes. Missing selected cells are rejected.",
        example: "Enforce a unique multi-column key across imported rows.",
        requires: &["data.parse_cell@0.1.0"],
        aliases: &[
            "composite key",
            "compound uniqueness",
            "duplicate key columns",
            "nullable unique constraint",
        ],
    }
    "data.duplicate_keys@0.1.0" => "duplicate_keys.rs" {
        binding: stringify!(use app_components::duplicate_keys::duplicate_keys;),
        interface: "duplicate_keys(rows: &[T], key) -> BTreeMap<K,Vec<usize>>",
        name: "Duplicate import key groups",
        purpose: "Find all repeated keys and report every row index in each duplicate group.",
        assumption: "Key callback returns Ord key; output sorted by key, row positions zero-based.",
        example: "Report all duplicate identifiers in an imported file.",
        requires: &[],
        aliases: &[
            "detect duplicates",
            "unique key validation",
            "duplicate rows",
            "duplicate ids",
        ],
    }
    "data.foreign_key_issues@0.1.0" => "foreign_key_issues.rs" {
        binding: stringify!(use app_components::foreign_key_issues::foreign_key_issues;),
        interface: "foreign_key_issues(rows: &[T], target_keys: &BTreeSet<K>, reference) -> Vec<ForeignKeyIssue<K>>",
        name: "Missing foreign key references",
        purpose: "Report each row with a present reference absent from the target key set.",
        assumption: "None means allowed absence; caller validates required values separately. Row positions zero-based.",
        example: "Validate child row identifiers against imported parent records.",
        requires: &[],
        aliases: &[
            "referential integrity",
            "missing references",
            "foreign key validation",
            "dangling reference",
        ],
    }
    "data.missingness_matrix@0.1.0" => "missingness_matrix.rs" {
        binding: stringify!(use app_components::missingness_matrix::missingness_summary;),
        interface: "missingness_summary(matrix: &[Vec<CellState>], width: usize) -> Result<MissingnessSummary, MatrixShapeError>",
        name: "Missing vs invalid completeness matrix",
        purpose: "Summarize present, missing and invalid cell counts per row, per column and overall in floor basis points.",
        assumption: "Missing and invalid stay distinct. Every row must match the declared width.",
        example: "missingness_summary(&rows, width)",
        requires: &[],
        aliases: &["data completeness", "null profile", "invalid cell rate", "quality matrix"],
    }
    "data.outlier_fence_report@0.1.0" => "outlier_fence_report.rs" {
        binding: stringify!(use app_components::outlier_fence_report::outlier_fence_report;),
        interface: "outlier_fence_report(observations: &[Observation]) -> OutlierFenceReport",
        name: "Exact integer Tukey outlier fence report",
        purpose: "Compute exact widened integer Tukey IQR fences over valid i64 readings while counting missing and invalid entries separately and returning original outlier indices.",
        assumption: "Uses exclusive-median quartile split and quadrupled fence coordinates to avoid half-integer truncation. Fewer than two valid entries yields None fences.",
        example: "outlier_fence_report(&observations)",
        requires: &[],
        aliases: &["tukey fences", "iqr outliers", "exact outlier detection", "outlier report"],
    }
    "data.unique_constraint_index@0.1.0" => "unique_constraint_index.rs" {
        binding: stringify!(use app_components::unique_constraint_index::UniqueConstraintIndex;),
        interface: "UniqueConstraintIndex::default() · try_insert(id, key), replace(id, key), remove(&id), key_of(&id), id_of(&key)",
        name: "Mutable unique secondary-key guard",
        purpose: "Enforce a strict bijection between primary IDs and unique secondary keys with atomic rollback and colliding ID returned intact on failure.",
        assumption: "Both maps stay strictly synchronized on every success and completely unchanged on every error.",
        example: "UniqueConstraintIndex::<u64, String>::default()",
        requires: &[],
        aliases: &["unique constraint", "secondary key index", "bijection guard", "duplicate key rollback"],
    }
}
