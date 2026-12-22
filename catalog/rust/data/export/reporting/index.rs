modules! {
    "data.pivot_counts@0.1.0" => "pivot_counts.rs" {
        binding: stringify!(use app_components::pivot_counts::pivot_counts;),
        interface: "pivot_counts(rows,row_key,column_key)->BTreeMap<R,BTreeMap<C,usize>>",
        name: "Sparse count pivot",
        purpose: "Count records by ordered row and column keys without materializing absent combinations.",
        assumption: "Caller supplies keys; missing combinations have no entry.",
        example: "Summarize tickets by team and status.",
        requires: &[],
        aliases: &["cross tab", "pivot table", "contingency counts"],
    }
    "data.dense_pivot@0.1.0" => "dense_pivot.rs" {
        binding: stringify!(use app_components::dense_pivot::dense_pivot;),
        interface: "dense_pivot(pivot,columns,max_cells)->Result<Vec<(&R,Vec<usize>)>,DensePivotError>",
        name: "Bounded dense pivot layout",
        purpose: "Fill absent pivot combinations with zeros using ordered columns and a cell budget.",
        assumption: "Chosen columns must be unique and include every observed column; output rows ordered by key.",
        example: "Render sparse counts as a rectangular report.",
        requires: &["data.pivot_counts@0.1.0"],
        aliases: &["rectangular pivot", "fill absent categories"],
    }
    "data.table_totals@0.1.0" => "table_totals.rs" {
        binding: stringify!(use app_components::table_totals::table_totals;),
        interface: "table_totals(rows:&[Vec<u64>],width:usize)->Result<TableTotals,TableTotalError>",
        name: "Checked report margins",
        purpose: "Compute row totals, column totals and grand total together while rejecting ragged or overflowing reports.",
        assumption: "Cells use common unsigned units; every row has declared width.",
        example: "Add margins to a pivot report.",
        requires: &[],
        aliases: &["grand total", "row column totals"],
    }
    "data.ratio_basis_points@0.1.0" => "ratio_basis_points.rs" {
        binding: stringify!(use app_components::ratio_basis_points::ratio_basis_points;),
        interface: "ratio_basis_points(values:&[u64],total:u64)->Result<Vec<u16>,RatioError>",
        name: "Exact report proportions",
        purpose: "Convert measures into floor basis-point shares under a common denominator.",
        assumption: "Supplied shares must not exceed positive total; residual is unallocated.",
        example: "Report utilization shares without floating-point rounding.",
        requires: &[],
        aliases: &["share basis points", "integer percentages"],
    }
    "data.allocated_shares@0.1.0" => "allocated_shares.rs" {
        binding: stringify!(use app_components::allocated_shares::allocated_shares;),
        interface: "allocated_shares(weights:&[u64],units:u64)->Result<Vec<u64>,AllocationError>",
        name: "Largest remainder allocation",
        purpose: "Allocate fixed indivisible units proportionally to weights using stable remainder ordering.",
        assumption: "Weight sum must be positive for positive allocation; ties favor original order.",
        example: "Assign fixed capacity proportionally across teams.",
        requires: &[],
        aliases: &["largest remainder", "proportional integer allocation"],
    }
    "data.bounded_table_preview@0.1.0" => "bounded_table_preview.rs" {
        binding: stringify!(use app_components::bounded_table_preview::bounded_table_preview;),
        interface: "bounded_table_preview(rows,width,row_limit,cell_limit)->Result<TablePreview<'_,T>,usize>",
        name: "Size-bounded report preview",
        purpose: "Select a rectangular prefix under row and cell budgets, counting omitted rows.",
        assumption: "All rows validated for declared width even outside preview; zero-width rows still count toward budget.",
        example: "Preview large generated exports.",
        requires: &[],
        aliases: &["report preview", "bounded table rows"],
    }
    "data.report_sections@0.1.0" => "report_sections.rs" {
        binding: stringify!(use app_components::report_sections::report_sections;),
        interface: "report_sections(rows,key)->Result<Vec<(K,Range<usize>)>,usize>",
        name: "Contiguous report sections",
        purpose: "Group adjacent rows into section ranges, rejecting keys that reappear after a different section.",
        assumption: "Each key must occupy one contiguous range; offsets half-open.",
        example: "Validate grouped details before emitting section summaries.",
        requires: &[],
        aliases: &["grouped report sections", "section ranges"],
    }
    "data.section_subtotals@0.1.0" => "section_subtotals.rs" {
        binding: stringify!(use app_components::section_subtotals::section_subtotals;),
        interface: "section_subtotals(rows,key,value)->Result<Vec<(K,u64)>,SubtotalError>",
        name: "Checked contiguous report subtotals",
        purpose: "Validate section contiguity and compute per-section unsigned sums in original order.",
        assumption: "Group occupies one contiguous section; amounts share units.",
        example: "Generate subtotal rows for a grouped shipment report.",
        requires: &["data.report_sections@0.1.0"],
        aliases: &["section subtotal", "group breaks"],
    }
    "data.rollup_pivot_table@0.1.0" => "rollup_pivot_table.rs" {
        binding: stringify!(use app_components::rollup_pivot_table::rollup_pivot_table;),
        interface: "rollup_pivot_table(rows, row_key, column_key, value) -> Result<RollupPivotTable<R, C>, RollupPivotError>",
        name: "Signed rollup pivot matrix",
        purpose: "Aggregate signed i128 observations into an ordered 2D pivot matrix with cell sums, row totals, column totals, and grand total using checked arithmetic.",
        assumption: "Absent row-column intersections materialize as zero. Any i128 overflow in cell sums or margins returns an error.",
        example: "Build a signed quarterly revenue pivot table with checked totals.",
        requires: &[],
        aliases: &[
            "signed pivot table",
            "2d rollup matrix",
            "pivot margins",
            "grand total pivot",
        ],
    }
    "data.diff_summary_table@0.1.0" => "diff_summary_table.rs" {
        binding: stringify!(use app_components::diff_summary_table::diff_summary_table;),
        interface: "diff_summary_table<K: Ord + Clone>(before: &[(K, u64)], after: &[(K, u64)]) -> Result<Vec<MetricDiffRow<K>>, DiffMetricError>",
        name: "Keyed metric diff summary",
        purpose: "Compare before and after keyed unsigned metrics returning exact i128 deltas and truncated basis-point changes with None on zero baseline.",
        assumption: "Duplicate keys in either input are rejected. Absent keys default to zero; zero baselines report change_bps as None.",
        example: "Summarize baseline versus current counters without floating-point NaN.",
        requires: &[],
        aliases: &[
            "metric diff",
            "delta basis points",
            "before after comparison",
            "zero baseline change",
        ],
    }
    "data.bounded_change_batches@0.1.0" => "bounded_change_batches.rs" {
        binding: stringify!(use app_components::bounded_change_batches::bounded_change_batches;),
        interface: "bounded_change_batches<T>(entries: &[T], batch_size: NonZeroUsize) -> Vec<ChangeBatch<'_, T>>",
        name: "Bounded export change batches",
        purpose: "Split ordered change entries into fixed-size numbered export batches preserving key order, sequence index, and final batch flag.",
        assumption: "Caller supplies entries in desired key order; empty input returns zero batches.",
        example: "Emit ordered change records in bounded numbered export payloads.",
        requires: &[],
        aliases: &[
            "export batches",
            "numbered chunks",
            "final batch flag",
            "change stream paging",
        ],
    }
}
