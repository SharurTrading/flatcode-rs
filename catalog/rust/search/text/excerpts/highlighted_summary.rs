//! Highlighted summary segments composed over [`multi_match_excerpt`].
//!
//! ```rust
//! use app_components::highlighted_summary::highlighted_summary;
//!
//! let text = "alpha beta gamma delta";
//! let hit = 6..10;
//! let hits = std::slice::from_ref(&hit);
//! let parts = highlighted_summary(text, hits, 3, 1, None);
//! assert_eq!(
//!     parts,
//!     vec![
//!         app_components::highlighted_summary::SummaryPart::Ellipsis,
//!         app_components::highlighted_summary::SummaryPart::Text(
//!             "ha ",
//!         ),
//!         app_components::highlighted_summary::SummaryPart::Match(
//!             "beta",
//!         ),
//!         app_components::highlighted_summary::SummaryPart::Text(
//!             " ga",
//!         ),
//!         app_components::highlighted_summary::SummaryPart::Ellipsis,
//!     ]
//! );
//!
//! let capped = highlighted_summary(text, hits, 3, 1, Some(5));
//! assert_eq!(
//!     capped,
//!     vec![
//!         app_components::highlighted_summary::SummaryPart::Ellipsis,
//!         app_components::highlighted_summary::SummaryPart::Text(
//!             "ha ",
//!         ),
//!         app_components::highlighted_summary::SummaryPart::Match(
//!             "be",
//!         ),
//!         app_components::highlighted_summary::SummaryPart::Ellipsis,
//!     ]
//! );
//! ```

pub use crate::multi_match_excerpt::ExcerptWindow;
use crate::multi_match_excerpt::multi_match_excerpt;
use std::ops::Range;

/// One rendered segment of a highlighted excerpt summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryPart<'a> {
    /// Unmatched context slice borrowed from the source text.
    Text(&'a str),
    /// Highlighted match slice borrowed from the source text.
    Match(&'a str),
    /// Omission marker inserted before, between, or after truncated windows.
    Ellipsis,
}

/// Builds highlighted summary parts from `hits` using [`multi_match_excerpt`],
/// guaranteeing valid UTF-8 boundaries and zero-copy borrowed slices.
///
/// When `max_scalars` is `Some(budget)`, emitted `Text` and `Match` slices
/// contain at most `budget` Unicode scalar values in total (`Ellipsis` markers
/// are not counted against the source scalar budget).
#[must_use]
pub fn highlighted_summary<'a>(
    text: &'a str,
    hits: &[Range<usize>],
    radius: usize,
    max_windows: usize,
    max_scalars: Option<usize>,
) -> Vec<SummaryPart<'a>> {
    if text.is_empty() || hits.is_empty() || max_windows == 0 || max_scalars == Some(0) {
        return Vec::new();
    }
    let windows = multi_match_excerpt(text, hits, radius, max_windows);
    if windows.is_empty() {
        return Vec::new();
    }

    let mut parts = Vec::new();
    let mut remaining = max_scalars;
    let mut last_end: usize = 0;

    for (idx, window) in windows.iter().enumerate() {
        if (idx == 0 && window.range.start > 0) || idx > 0 {
            push_ellipsis(&mut parts);
        }
        let exhausted = emit_window(text, window, &mut remaining, &mut last_end, &mut parts);
        if exhausted {
            if last_end < text.len() {
                push_ellipsis(&mut parts);
            }
            return parts;
        }
    }

    if last_end < text.len() {
        push_ellipsis(&mut parts);
    }
    parts
}

fn emit_window<'a>(
    text: &'a str,
    window: &ExcerptWindow,
    remaining: &mut Option<usize>,
    last_end: &mut usize,
    parts: &mut Vec<SummaryPart<'a>>,
) -> bool {
    let mut cursor = window.range.start;
    for hit in &window.hits {
        if cursor < hit.start
            && push_slice(text, cursor..hit.start, false, remaining, last_end, parts)
        {
            return true;
        }
        if push_slice(text, hit.clone(), true, remaining, last_end, parts) {
            return true;
        }
        cursor = hit.end;
    }
    if cursor < window.range.end {
        return push_slice(
            text,
            cursor..window.range.end,
            false,
            remaining,
            last_end,
            parts,
        );
    }
    false
}

fn push_slice<'a>(
    text: &'a str,
    range: Range<usize>,
    is_match: bool,
    remaining: &mut Option<usize>,
    last_end: &mut usize,
    parts: &mut Vec<SummaryPart<'a>>,
) -> bool {
    let Some(slice) = text.get(range.clone()) else {
        return false;
    };
    if slice.is_empty() {
        return false;
    }
    let Some(budget) = remaining.as_mut() else {
        *last_end = range.end;
        parts.push(wrap_part(slice, is_match));
        return false;
    };
    if *budget == 0 {
        return true;
    }
    let (prefix, used) = take_scalar_prefix(slice, *budget);
    *budget = budget.saturating_sub(used);
    if !prefix.is_empty() {
        *last_end = range.start.saturating_add(prefix.len());
        parts.push(wrap_part(prefix, is_match));
    }
    prefix.len() < slice.len() || *budget == 0
}

fn wrap_part(slice: &str, is_match: bool) -> SummaryPart<'_> {
    if is_match {
        SummaryPart::Match(slice)
    } else {
        SummaryPart::Text(slice)
    }
}

fn push_ellipsis(parts: &mut Vec<SummaryPart<'_>>) {
    if !matches!(parts.last(), Some(SummaryPart::Ellipsis)) {
        parts.push(SummaryPart::Ellipsis);
    }
}

fn take_scalar_prefix(text: &str, max_scalars: usize) -> (&str, usize) {
    if max_scalars == 0 {
        return ("", 0);
    }
    let mut count: usize = 0;
    for (byte_idx, ch) in text.char_indices() {
        if count == max_scalars {
            return (&text[..byte_idx], count);
        }
        count = count.saturating_add(1);
        let next_end = byte_idx.saturating_add(ch.len_utf8());
        if next_end == text.len() {
            return (text, count);
        }
    }
    (text, count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_leading_middle_and_trailing_ellipsis_across_windows() {
        let text = "0123456789 alpha 0123456789 beta 0123456789";
        let parts = highlighted_summary(text, &[11..16, 28..32], 1, 2, None);
        assert_eq!(
            parts,
            vec![
                SummaryPart::Ellipsis,
                SummaryPart::Text(" "),
                SummaryPart::Match("alpha"),
                SummaryPart::Text(" "),
                SummaryPart::Ellipsis,
                SummaryPart::Text(" "),
                SummaryPart::Match("beta"),
                SummaryPart::Text(" "),
                SummaryPart::Ellipsis,
            ]
        );
    }

    #[test]
    fn truncates_on_unicode_scalar_boundaries_without_splitting_utf8() {
        let text = "aβc👀d";
        // byte offsets: a=0..1, β=1..3, c=3..4, 👀=4..8, d=8..9
        let parts = highlighted_summary(text, std::slice::from_ref(&(1..8)), 1, 1, Some(3));
        assert_eq!(
            parts,
            vec![
                SummaryPart::Text("a"),
                SummaryPart::Match("βc"),
                SummaryPart::Ellipsis,
            ]
        );

        let full = highlighted_summary(text, std::slice::from_ref(&(0..9)), 0, 1, Some(5));
        assert_eq!(full, vec![SummaryPart::Match("aβc👀d")]);
    }

    #[test]
    fn returns_empty_for_zero_budget_zero_windows_or_invalid_hits() {
        let text = "β alpha";
        let split_utf8 = 0..1;
        let alpha_hit = 3..8;
        assert_eq!(
            highlighted_summary(text, std::slice::from_ref(&split_utf8), 1, 2, None),
            []
        );
        assert_eq!(
            highlighted_summary(text, std::slice::from_ref(&alpha_hit), 1, 0, None),
            []
        );
        assert_eq!(
            highlighted_summary(text, std::slice::from_ref(&alpha_hit), 1, 2, Some(0)),
            []
        );
        assert_eq!(
            highlighted_summary("", std::slice::from_ref(&split_utf8), 1, 2, None),
            []
        );
        assert_eq!(highlighted_summary(text, &[], 1, 2, None), []);
    }
}
