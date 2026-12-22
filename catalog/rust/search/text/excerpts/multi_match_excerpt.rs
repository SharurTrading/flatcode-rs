//! Merge nearby match spans into non-overlapping UTF-8-safe excerpt windows.
//!
//! ```rust
//! use app_components::multi_match_excerpt::multi_match_excerpt;
//!
//! let text = "alpha beta gamma delta epsilon zeta eta theta";
//! let windows = multi_match_excerpt(text, &[0..5, 6..10, 40..45], 2, 2);
//! assert_eq!(windows.len(), 2);
//! assert_eq!(&text[windows[0].range.clone()], "alpha beta g");
//! assert_eq!(windows[0].hits.len(), 2);
//! assert_eq!(&text[windows[1].range.clone()], "a theta");
//! ```

use crate::context_range::context_range;
use std::ops::Range;

/// One contiguous excerpt window and its contained original match ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExcerptWindow {
    /// Valid UTF-8 byte range in the original text.
    pub range: Range<usize>,
    /// Sorted, non-overlapping nonempty match byte ranges inside `range`.
    pub hits: Vec<Range<usize>>,
}

/// Expands valid nonempty `hits` by `radius` Unicode scalars on each side,
/// merges overlapping or adjacent windows, and returns at most `max_windows`
/// windows in source order. Empty or invalid UTF-8 ranges are skipped so
/// returned hits remain compatible with `highlight_segments`.
#[must_use]
pub fn multi_match_excerpt(
    text: &str,
    hits: &[Range<usize>],
    radius: usize,
    max_windows: usize,
) -> Vec<ExcerptWindow> {
    if max_windows == 0 || hits.is_empty() {
        return Vec::new();
    }
    let mut expanded: Vec<(Range<usize>, Range<usize>)> = hits
        .iter()
        .filter_map(|hit| {
            if hit.is_empty() {
                return None;
            }
            let window = context_range(text, hit.clone(), radius)?;
            Some((window, hit.clone()))
        })
        .collect();
    if expanded.is_empty() {
        return Vec::new();
    }
    expanded.sort_by_key(|(win, hit)| (win.start, hit.start, hit.end));

    let mut windows: Vec<ExcerptWindow> = Vec::new();
    for (win, hit) in expanded {
        if let Some(last) = windows.last_mut()
            && win.start <= last.range.end
        {
            last.range.end = last.range.end.max(win.end);
            if let Some(prev_hit) = last.hits.last_mut()
                && hit.start <= prev_hit.end
            {
                prev_hit.end = prev_hit.end.max(hit.end);
            } else {
                last.hits.push(hit);
            }
            continue;
        }
        if windows.len() >= max_windows {
            break;
        }
        windows.push(ExcerptWindow {
            range: win,
            hits: vec![hit],
        });
    }
    windows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_adjacent_and_overlapping_windows_across_utf8_boundaries() {
        // "aβcd__efgh__ijkl": β is 1..3, c is 3..4, d is 4..5, _e is 6..8, _i is 12..14.
        let text = "aβcd__efgh__ijkl";
        let windows = multi_match_excerpt(text, &[1..3, 6..8, 12..14], 2, 3);
        assert_eq!(windows.len(), 1);
        assert_eq!(&text[windows[0].range.clone()], "aβcd__efgh__ijk");
        assert_eq!(windows[0].hits, vec![1..3, 6..8, 12..14]);

        let split = multi_match_excerpt(text, &[1..3, 5..7, 13..15], 1, 3);
        assert_eq!(split.len(), 2);
        assert_eq!(&text[split[0].range.clone()], "aβcd__e");
        assert_eq!(split[0].hits, vec![1..3, 5..7]);
        assert_eq!(&text[split[1].range.clone()], "_ijk");
    }

    #[test]
    fn skips_empty_and_invalid_utf8_ranges_and_respects_window_limit() {
        let text = "β alpha beta gamma";
        let windows = multi_match_excerpt(text, &[0..1, 3..3, 3..8, 14..19], 0, 1);
        assert_eq!(windows.len(), 1);
        assert_eq!(&text[windows[0].range.clone()], "alpha");
        let zero_limit = multi_match_excerpt(text, std::slice::from_ref(&(3..8)), 1, 0);
        assert_eq!(zero_limit, []);
        assert_eq!(multi_match_excerpt(text, &[], 2, 3), []);
    }
}
