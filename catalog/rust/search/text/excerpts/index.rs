modules! {
    "search.context_range@0.1.0" => "context_range.rs" {
        binding: stringify!(use app_components::context_range::context_range;),
        interface: "context_range(text:&str,hit:Range<usize>,radius:usize)->Option<Range<usize>>",
        name: "Bounded text excerpt",
        purpose: "Extend a matched byte range by a character budget on each side without losing UTF-8 boundaries.",
        assumption: "Character budget counts scalar values. Invalid match offsets return None.",
        example: "context_range(body, span, 30)",
        requires: &[],
        aliases: &["snippet around match", "context window", "truncate unicode text"],
    }
    "search.highlight_segments@0.1.0" => "highlight_segments.rs" {
        binding: stringify!(use app_components::highlight_segments::highlight_segments;),
        interface: "highlight_segments<'a>(text:&'a str,spans:&[Range<usize>])->Option<Vec<(&'a str,bool)>>",
        name: "Display highlight segments",
        purpose: "Split a string into matched and unmatched runs without splitting a UTF-8 scalar.",
        assumption: "Unordered byte ranges may overlap or touch. Reject any reversed or invalid boundary including empty ranges.",
        example: "highlight_segments(title, &hits)",
        requires: &[],
        aliases: &["highlight text", "render search hits", "coalesce match spans"],
    }
    "search.phrase_excerpt@0.1.0" => "phrase_excerpt.rs" {
        binding: stringify!(use app_components::phrase_excerpt::phrase_excerpt;),
        interface: "phrase_excerpt<'a>(text:&'a str, query:&str,radius:usize)->Option<Vec<(&'a str,bool)>>",
        name: "Highlighted phrase excerpt",
        purpose: "Show the first matching phrase in surrounding text and highlight complete occurrences inside the excerpt.",
        assumption: "Context counts scalars on each side. Empty query or no match returns None.",
        example: "phrase_excerpt(notes, \"deploy now\", 24)",
        requires: &["search.phrase_spans@0.1.0", "search.context_range@0.1.0", "search.highlight_segments@0.1.0"],
        aliases: &["search preview", "phrase highlights", "matching excerpt"],
    }
    "search.multi_match_excerpt@0.1.0" => "multi_match_excerpt.rs" {
        binding: stringify!(use app_components::multi_match_excerpt::multi_match_excerpt;),
        interface: "multi_match_excerpt(text: &str, hits: &[Range<usize>], radius: usize, max_windows: usize) -> Vec<ExcerptWindow>",
        name: "Multi-window search excerpts",
        purpose: "Expand nearby match spans by Unicode scalar radius, merge overlapping windows and cap the returned window count.",
        assumption: "Invalid UTF-8 hit ranges are skipped. Contained hit ranges are sorted and coalesced.",
        example: "multi_match_excerpt(body, &spans, 24, 3)",
        requires: &["search.context_range@0.1.0"],
        aliases: &["multiple snippets", "coalesced excerpts", "search hit windows"],
    }
    "search.highlighted_summary@0.1.0" => "highlighted_summary.rs" {
        binding: stringify!(use app_components::highlighted_summary::highlighted_summary;),
        interface: "highlighted_summary<'a>(text: &'a str, hits: &[Range<usize>], radius: usize, max_windows: usize, max_scalars: Option<usize>) -> Vec<SummaryPart<'a>>",
        name: "Budgeted highlighted summary",
        purpose: "Compose multi_match_excerpt into Text, Match, and Ellipsis parts with guaranteed UTF-8 boundaries and optional Unicode scalar budget.",
        assumption: "Invalid or empty hit ranges are skipped. Ellipsis markers are excluded from max_scalars budget.",
        example: "highlighted_summary(body, &spans, 16, 2, Some(120))",
        requires: &["search.multi_match_excerpt@0.1.0"],
        aliases: &["highlighted snippet", "excerpt summary", "search preview with ellipsis"],
    }
}
