modules! {
    "data.row_width_issues@0.1.0" => "row_width_issues.rs" {
        binding: stringify!(use app_components::row_width_issues::row_width_issues;),
        interface: "row_width_issues<T>(rows:&[Vec<T>],expected:usize)->Vec<RowWidthIssue>",
        name: "Row width diagnostics",
        purpose: "Locate every ragged row, recording actual and expected width.",
        assumption: "Row positions are zero-based; zero expected columns is allowed.",
        example: "Locate malformed table rows before projection.",
        requires: &[],
        aliases: &["ragged table", "column count mismatch"],
    }
    "data.required_when@0.1.0" => "required_when.rs" {
        binding: stringify!(use app_components::required_when::required_when;),
        interface: "required_when(rows,applies,present)->Vec<usize>",
        name: "Conditional required-field validation",
        purpose: "Report rows whose required field is absent when a caller-supplied condition is true.",
        assumption: "Presence and condition are defined by caller; nonapplicable rows are omitted.",
        example: "Require shipment tracking when order state is dispatched.",
        requires: &[],
        aliases: &["conditional mandatory field", "required if"],
    }
    "data.exclusive_fields@0.1.0" => "exclusive_fields.rs" {
        binding: stringify!(use app_components::exclusive_fields::exclusive_fields;),
        interface: "exclusive_fields(rows:&[Vec<Option<T>>],choices:&[usize])->Result<Vec<ExclusiveIssue>,ExclusiveConfig>",
        name: "Exclusive field sets",
        purpose: "Report rows with either no populated alternative or multiple populated alternatives among declared columns.",
        assumption: "Input rows must contain every chosen column; choices must be distinct and nonempty.",
        example: "Validate exactly one alternate contact mechanism is provided.",
        requires: &[],
        aliases: &["one of fields", "exclusive option columns"],
    }
    "data.allowed_transitions@0.1.0" => "allowed_transitions.rs" {
        binding: stringify!(use app_components::allowed_transitions::allowed_transitions;),
        interface: "allowed_transitions<T:Ord>(states:&[T],allowed:&[(T,T)])->Vec<usize>",
        name: "Sequence transition diagnostics",
        purpose: "Identify transitions absent from an explicit directed allowlist, preserving both record positions.",
        assumption: "Adjacent observations are checked, including repeated states; an empty allowlist permits no transition.",
        example: "Detect forbidden state progressions in historical data.",
        requires: &[],
        aliases: &["transition audit", "sequence state validation"],
    }
    "data.sequence_holes@0.1.0" => "sequence_holes.rs" {
        binding: stringify!(use app_components::sequence_holes::sequence_holes;),
        interface: "sequence_holes(first:u64,last:u64,observed:&[u64])->Result<Vec<RangeInclusive<u64>>,SequenceIssue>",
        name: "Numbered sequence completeness",
        purpose: "Inspect a strictly increasing sequence against an inclusive promised span and return compact missing ranges.",
        assumption: "The span must not be inverted; observations must be unique and within it; range ends inclusive.",
        example: "Check an imported shipment-number span for missing records.",
        requires: &[],
        aliases: &["missing sequence numbers", "gap ranges"],
    }
    "data.row_rule_issues@0.1.0" => "row_rule_issues.rs" {
        binding: stringify!(use app_components::row_rule_issues::row_rule_issues;),
        interface: "row_rule_issues(rows,rules:&[R],check)->Vec<RuleIssue<E>>",
        name: "Named row-rule diagnostics",
        purpose: "Run independent validation rules for every row and collect all failures with stable row and rule coordinates.",
        assumption: "Caller owns rule semantics; every rule runs even after other failures.",
        example: "Return all violations in an import preview.",
        requires: &[],
        aliases: &["business rules", "row validation failures"],
    }
    "data.diagnostic_budget@0.1.0" => "diagnostic_budget.rs" {
        binding: stringify!(use app_components::diagnostic_budget::diagnostic_budget;),
        interface: "diagnostic_budget(issues:&[RuleIssue<E>],limit:usize)->DiagnosticBudget<'_,E>",
        name: "Bounded row issue summary",
        purpose: "Retain a bounded prefix of diagnostics while counting all issues by rule and affected row.",
        assumption: "Issue positions supplied by caller; summary counts issue occurrences and distinct affected rows.",
        example: "Display a bounded sample while accurately reporting totals.",
        requires: &["data.row_rule_issues@0.1.0"],
        aliases: &["validation report", "issue truncation"],
    }
    "data.balanced_totals@0.1.0" => "balanced_totals.rs" {
        binding: stringify!(use app_components::balanced_totals::balanced_totals;),
        interface: "balanced_totals(declared:u64,lines:&[u64])->Result<(),BalanceError>",
        name: "Declared total validation",
        purpose: "Compare checked sums of line quantities against a declared unsigned total and distinguish overflow from mismatch.",
        assumption: "Use a common integer unit; empty line set totals zero.",
        example: "Validate shipment manifest quantity against its listed boxes.",
        requires: &[],
        aliases: &["total cross check", "control total"],
    }
    "data.batch_validation_gate@0.1.0" => "batch_validation_gate.rs" {
        binding: stringify!(use app_components::batch_validation_gate::validate_batch_all_or_nothing;),
        interface: "validate_batch_all_or_nothing(items: Vec<T>, key, check) -> Result<Vec<T>, BatchGateError<T, E>>",
        name: "All-or-nothing batch validation",
        purpose: "Validate per-item rules and batch-wide key uniqueness together, returning the original owned batch intact on failure.",
        assumption: "Every rule runs before returning; duplicate keys record the first matching index.",
        example: "validate_batch_all_or_nothing(items, key, check)",
        requires: &[],
        aliases: &["atomic batch validation", "transactional validation", "batch gate"],
    }
    "data.schema_compatibility@0.1.0" => "schema_compatibility.rs" {
        binding: stringify!(use app_components::schema_compatibility::compare_schemas;),
        interface: "compare_schemas(old_schema: &[FieldSpec<N, T>], new_schema: &[FieldSpec<N, T>]) -> Result<SchemaReport<'_, N>, DuplicateFieldError<'_, N>>",
        name: "Schema compatibility classifier",
        purpose: "Compare old and new ordered field schemas and classify every difference as Compatible, Warning, or Breaking with an explicit reason.",
        assumption: "Field names must be unique within each schema. Reordering checks relative order among shared fields only.",
        example: "compare_schemas(&old_schema, &new_schema)",
        requires: &[],
        aliases: &["schema diff", "breaking schema change", "schema evolution", "field compatibility"],
    }
    "data.cross_field_rules@0.1.0" => "cross_field_rules.rs" {
        binding: stringify!(use app_components::cross_field_rules::validate_cross_field_rules;),
        interface: "validate_cross_field_rules(record: &BTreeMap<K, Option<i64>>, rules: &[CrossFieldRule<K>]) -> Vec<CrossFieldViolation<'_, K>>",
        name: "Declarative cross-field rule validator",
        purpose: "Evaluate LessOrEqual, StrictlyLess, RequiredTogether, and MutuallyExclusive rules across keyed integer records and collect every violation.",
        assumption: "Missing keys and None values both mean absent. Order rules apply only when both fields are present.",
        example: "validate_cross_field_rules(&record, &rules)",
        requires: &[],
        aliases: &["cross field validation", "field pair rules", "mutually exclusive", "required together"],
    }
}
