//! Reporting missing optional or required references in imported rows.

use std::collections::BTreeSet;

/// A missing reference from an input row.
#[derive(Debug, Eq, PartialEq)]
pub struct ForeignKeyIssue<K> {
    /// Zero-based row index.
    pub row: usize,
    /// Reference absent from the target key set.
    pub key: K,
}

/// Returns all present references missing from the supplied target keys.
/// The reference callback returns `None` for an allowed absent reference.
/// Required absence must be validated by the caller's schema.
#[must_use]
pub fn foreign_key_issues<'a, T, K: Ord>(
    rows: &'a [T],
    target_keys: &BTreeSet<K>,
    mut reference: impl FnMut(&'a T) -> Option<K>,
) -> Vec<ForeignKeyIssue<K>> {
    rows.iter()
        .enumerate()
        .filter_map(|(row, value)| {
            let key = reference(value)?;
            (!target_keys.contains(&key)).then_some(ForeignKeyIssue { row, key })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_missing_keys_by_row_and_skips_nulls() {
        let rows = [Some("a"), Some("b"), None, Some("b"), Some("c")];
        let keys = BTreeSet::from(["a", "c"]);
        assert_eq!(
            foreign_key_issues(&rows, &keys, |row| *row),
            vec![
                ForeignKeyIssue { row: 1, key: "b" },
                ForeignKeyIssue { row: 3, key: "b" },
            ]
        );
    }

    #[test]
    fn handles_empty_rows_or_empty_referenced_keys() {
        let rows = [Some("a"), Some("b"), None, Some("b"), Some("c")];
        let keys = BTreeSet::from(["a", "c"]);
        assert_eq!(foreign_key_issues(&rows[..0], &keys, |row| *row), []);
        assert_eq!(
            foreign_key_issues(&[Some("a")], &BTreeSet::new(), |row| *row),
            [ForeignKeyIssue { row: 0, key: "a" }]
        );
    }
}
