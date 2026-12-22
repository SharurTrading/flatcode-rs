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
}
