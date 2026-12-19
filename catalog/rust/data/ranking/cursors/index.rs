modules! {
    "data.keyset_page@0.1.0" => "keyset_page.rs" {
        binding: stringify!(use app_components::keyset_page::keyset_page;),
        interface: "keyset_page(rows: &[T], after: Option<&K>, limit: NonZeroUsize, key) -> (&[T], Option<K>)",
        name: "Keyset cursor pagination",
        purpose: "Resume after a composite key and return a next cursor only when more rows exist.",
        assumption: "Input sorted ascending by unique key including tie breaker. A deleted cursor still resumes at the next larger key.",
        example: "keyset_page(&rows, cursor, size, order)",
        requires: &[],
        aliases: &["stable tie breaker", "cursor pagination", "seek after key"],
    }
    "data.ranked_cursor@0.1.0" => "ranked_cursor.rs" {
        binding: stringify!(use app_components::ranked_cursor::ranked_cursor;),
        interface: "ranked_cursor(rows: &[T], score, id, after: Option<(S, K)>, size: NonZeroUsize) -> CursorPage<T, S, K>",
        name: "Ranked cursor over unsorted records",
        purpose: "Order a snapshot by descending score and ascending ID, then resume after a score and ID pair.",
        assumption: "Unique IDs and stable scores within the snapshot. Returns borrowed rows plus the next cursor if needed.",
        example: "ranked_cursor(&rows, score, id, after, size)",
        requires: &["data.keyset_page@0.1.0"],
        aliases: &["leaderboard cursor", "descending seek page", "resume sorted results"],
    }
    "data.tie_window@0.1.0" => "tie_window.rs" {
        binding: stringify!(use app_components::tie_window::tie_window;),
        interface: "tie_window(rows: &[T], count: usize, score) -> &[T]",
        name: "Inclusive ranking cutoff",
        purpose: "Expand a top count to include every row tied with the last qualifying score.",
        assumption: "Rows are already sorted by score. Zero selects none. Equal scores must be contiguous.",
        example: "tie_window(&leaderboard, count, score)",
        requires: &[],
        aliases: &["top k with ties", "cutoff score", "include tied winners"],
    }
}
