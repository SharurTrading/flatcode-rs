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
    "data.bounded_cursor_pager@0.1.0" => "bounded_cursor_pager.rs" {
        binding: stringify!(use app_components::bounded_cursor_pager::BoundedCursorPager;),
        interface: "BoundedCursorPager<K>::new(max_pages,max_page_items), next_page(fetch:FnOnce(Option<&K>)->Result<CursorPage<K,T>,E>)->Result<Option<Vec<T>>,PagerError<K,T,E>>, cursor(), is_complete()",
        name: "Bounded cursor pager",
        purpose: "Advance an opaque cursor through bounded pages while detecting repeated cursors and preserving the last validated position.",
        assumption: "Fetch operations are supplied by the caller and may allocate page contents before validation. Cursor equality remains stable and fetch callbacks must leave borrowed cursors unchanged. Failed fetches and malformed pages do not advance cursor or consume page allowance.",
        example: "BoundedCursorPager::new(max_pages, max_page_items)",
        requires: &[],
        aliases: &["bounded cursor pager"],
    }
}
