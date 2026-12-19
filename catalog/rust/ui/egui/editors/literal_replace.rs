//! Explicit, non-mutating literal replacements.

/// Candidate document and number of literal matches.
#[derive(Debug, PartialEq, Eq)]
pub struct ReplacementPreview {
    /// Candidate text after applying every match.
    pub text: String,
    /// Number of non-overlapping replacements.
    pub count: usize,
}

/// Returns a preview for a nonempty needle, or None for an empty needle.
///
/// Matches are non-overlapping and refer to the original UTF-8 text.
/// Replacement text does not participate in further matches.
#[must_use]
pub fn literal_replace(text: &str, needle: &str, replacement: &str) -> Option<ReplacementPreview> {
    if needle.is_empty() {
        return None;
    }
    Some(ReplacementPreview {
        count: text.matches(needle).count(),
        text: text.replace(needle, replacement),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unicode_replacement_does_not_reprocess_inserted_text() {
        assert_eq!(
            literal_replace("éé", "é", "é!"),
            Some(ReplacementPreview {
                text: "é!é!".into(),
                count: 2
            })
        );
        assert_eq!(
            literal_replace("aaa", "aa", "b"),
            Some(ReplacementPreview {
                text: "ba".into(),
                count: 1
            })
        );
    }
    #[test]
    fn rejects_empty_needle_and_reports_no_matches() {
        assert_eq!(literal_replace("abc", "", "x"), None);
        assert_eq!(
            literal_replace("abc", "z", "x"),
            Some(ReplacementPreview {
                text: "abc".into(),
                count: 0
            })
        );
    }
}
