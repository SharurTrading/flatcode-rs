modules! {
    "data.scroll_to_reveal@0.1.0" => "scroll_to_reveal.rs" {
        binding: stringify!(use app_components::scroll_to_reveal::scroll_to_reveal;),
        interface: "scroll_to_reveal(viewport: std::ops::Range<u64>, item: std::ops::Range<u64>, content_length: u64) -> Option<u64>",
        name: "Scroll to reveal",
        purpose: "Compute the smallest viewport start that reveals an item without exceeding content bounds.",
        assumption: "Both intervals are half-open and within content; items larger than the viewport are aligned at their beginning.",
        example: "scroll_to_reveal(viewport, item, content_length)",
        requires: &[],
        aliases: &["scroll to reveal"],
    }
    "data.scroll_anchor_after_edit@0.1.0" => "scroll_anchor_after_edit.rs" {
        binding: stringify!(use app_components::scroll_anchor_after_edit::scroll_anchor_after_edit;),
        interface: "scroll_anchor_after_edit(anchor: usize, edit: std::ops::Range<usize>, inserted: usize, old_count: usize) -> Option<usize>",
        name: "Scroll anchor after edit",
        purpose: "Map an anchored row index through one contiguous insertion, deletion or replacement.",
        assumption: "Anchor and edit ranges refer to the pre-edit list; an anchor inside deleted content chooses the first replacement or next surviving row, then the prior row if necessary.",
        example: "scroll_anchor_after_edit(anchor, edit, inserted, old_count)",
        requires: &[],
        aliases: &["scroll anchor after edit"],
    }
    "data.center_content_span@0.1.0" => "center_content_span.rs" {
        proof: ("center_content_span.verus", "exact centered content bounds with trailing odd padding and rejection if content exceeds the container"),
        binding: stringify!(use app_components::center_content_span::center_content_span;),
        interface: "center_content_span(container: u64, content: u64) -> Option<std::ops::Range<u64>>",
        name: "Center content span",
        purpose: "Center a smaller integer-width content span within a container.",
        assumption: "Odd leftover units place the extra unit on the trailing side; content larger than the container is rejected.",
        example: "center_content_span(container, content)",
        requires: &[],
        aliases: &["center content span"],
    }
    "data.split_panel_widths@0.1.0" => "split_panel_widths.rs" {
        proof: ("split_panel_widths.verus", "exact clamped divider placement with both panel minima, total width conservation and infeasibility rejection"),
        binding: stringify!(use app_components::split_panel_widths::split_panel_widths;),
        interface: "split_panel_widths(total: u32, divider: u32, preferred_left: u32, min_left: u32, min_right: u32) -> Option<(u32, u32)>",
        name: "Split panel widths",
        purpose: "Resolve two panel widths while constraining a draggable divider to both panel minima.",
        assumption: "Panel widths exclude divider; returns None if minima cannot fit.",
        example: "split_panel_widths(total, divider, preferred_left, min_left, min_right)",
        requires: &[],
        aliases: &["split panel widths"],
    }
    "data.fit_grid_columns@0.1.0" => "fit_grid_columns.rs" {
        binding: stringify!(use app_components::fit_grid_columns::fit_grid_columns;),
        interface: "fit_grid_columns(width: u64, minimum_cell: std::num::NonZeroU64, gap: u64) -> u64",
        name: "Fit grid columns",
        purpose: "Count whole grid columns that fit a viewport including internal gaps only.",
        assumption: "No gap is placed after the final column; zero columns may fit.",
        example: "fit_grid_columns(width, minimum_cell, gap)",
        requires: &[],
        aliases: &["fit grid columns", "responsive column count"],
    }
    "data.fit_grid_cell_widths@0.1.0" => "fit_grid_cell_widths.rs" {
        binding: stringify!(use app_components::fit_grid_cell_widths::fit_grid_cell_widths;),
        interface: "fit_grid_cell_widths(width: u64, columns: std::num::NonZeroUsize, gap: u64) -> Option<Vec<u64>>",
        name: "Fit grid cell widths",
        purpose: "Distribute a viewport's remaining width among a fixed number of columns.",
        assumption: "Internal gaps are removed before distribution; earlier columns receive one extra unit on a remainder.",
        example: "fit_grid_cell_widths(width, columns, gap)",
        requires: &[],
        aliases: &["fit grid cell widths"],
    }
    "data.variable_row_offsets@0.1.0" => "variable_row_offsets.rs" {
        binding: stringify!(use app_components::variable_row_offsets::variable_row_offsets;),
        interface: "variable_row_offsets(heights: &[u32]) -> Vec<u128>",
        name: "Variable row offsets",
        purpose: "Calculate cumulative row boundaries for variable-height content.",
        assumption: "Includes a final sentinel; repeated offsets represent zero-height rows.",
        example: "variable_row_offsets(&heights)",
        requires: &[],
        aliases: &["variable row offsets"],
    }
    "data.row_at_height@0.1.0" => "row_at_height.rs" {
        binding: stringify!(use app_components::row_at_height::row_at_height;),
        interface: "row_at_height(offsets: &[u128], position: u128) -> Option<usize>",
        name: "Row at height",
        purpose: "Locate the positive-height row containing a vertical coordinate.",
        assumption: "Offsets must be ascending, begin at zero and include a sentinel end. Zero-height rows contain no positions.",
        example: "row_at_height(&offsets, position)",
        requires: &[],
        aliases: &["row at height"],
    }
    "data.visible_row_range@0.1.0" => "visible_row_range.rs" {
        binding: stringify!(use app_components::visible_row_range::visible_row_range;),
        interface: "visible_row_range(offsets: &[u128], viewport: std::ops::Range<u128>) -> Option<std::ops::Range<usize>>",
        name: "Visible row range",
        purpose: "Find the smallest contiguous row-index span enclosing rows intersecting a half-open vertical viewport.",
        assumption: "Offsets must start at zero, be sorted and include a final sentinel; zero-height rows may occur inside the returned span.",
        example: "visible_row_range(&offsets, viewport)",
        requires: &[],
        aliases: &["visible row range", "virtualized rows"],
    }
    "data.letterbox_raster_bounds@0.1.0" => "letterbox_raster_bounds.rs" {
        binding: stringify!(use app_components::letterbox_raster_bounds::letterbox_raster_bounds;),
        interface: "letterbox_raster_bounds(source:(u32,u32),container:(u32,u32))->Option<(u32,u32,u32,u32)>",
        name: "Letterbox raster bounds",
        purpose: "Place a fitted raster inside a container with centered integer padding.",
        assumption: "Returns (x, y, width, height); extra odd padding goes to the trailing side; source dimensions must be positive.",
        example: "letterbox_raster_bounds(source, container)",
        requires: &["data.aspect_fit_dimensions@0.1.0"],
        aliases: &["letterbox raster bounds"],
    }
    "data.span_to_covering_pixels@0.1.0" => "span_to_covering_pixels.rs" {
        binding: stringify!(use app_components::span_to_covering_pixels::span_to_covering_pixels;),
        interface: "span_to_covering_pixels(span:std::ops::Range<u64>,domain:std::ops::Range<u64>,pixels:u32)->Option<std::ops::Range<u32>>",
        name: "Span to covering pixels",
        purpose: "Map a bounded nonempty coordinate span to the smallest integer pixel span that covers it.",
        assumption: "Domain must be nonempty and contain the entire half-open span; zero-length query maps to an empty pixel range.",
        example: "span_to_covering_pixels(span, domain, pixels)",
        requires: &[],
        aliases: &["span to covering pixels"],
    }
}
