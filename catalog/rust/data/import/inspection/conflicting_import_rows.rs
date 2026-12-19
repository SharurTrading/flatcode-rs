//! Distinguish repeated identical and conflicting keyed rows.

use std::collections::BTreeMap;
/// Original row position and its first keyed representative.
#[derive(Debug, PartialEq, Eq)]
pub struct RepeatedRow {
    /// First keyed row.
    pub first: usize,
    /// Later keyed row.
    pub repeated: usize,
}
/// Duplicate import audit.
#[derive(Debug, PartialEq, Eq)]
pub struct DuplicateAudit {
    /// First positions for every distinct key, in source order.
    pub representatives: Vec<usize>,
    /// Later rows equal to their first representative.
    pub identical: Vec<RepeatedRow>,
    /// Later rows differing from their first representative.
    pub conflicting: Vec<RepeatedRow>,
}
/// Classifies duplicates by comparison to the first keyed row.
#[must_use]
pub fn conflicting_import_rows<T: Eq, K: Ord>(
    rows: &[T],
    mut key: impl FnMut(&T) -> K,
) -> DuplicateAudit {
    let mut seen = BTreeMap::new();
    let mut audit = DuplicateAudit {
        representatives: Vec::new(),
        identical: Vec::new(),
        conflicting: Vec::new(),
    };
    for (position, row) in rows.iter().enumerate() {
        match seen.entry(key(row)) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert((position, row));
                audit.representatives.push(position);
            }
            std::collections::btree_map::Entry::Occupied(entry) => {
                let &(first, original) = entry.get();
                let repeated = RepeatedRow {
                    first,
                    repeated: position,
                };
                if original == row {
                    audit.identical.push(repeated);
                } else {
                    audit.conflicting.push(repeated);
                }
            }
        }
    }
    audit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_each_repeat_against_first_not_latest() {
        assert_eq!(
            conflicting_import_rows(&[(1, "a"), (2, "b"), (1, "c"), (1, "a")], |r| r.0),
            DuplicateAudit {
                representatives: vec![0, 1],
                identical: vec![RepeatedRow {
                    first: 0,
                    repeated: 3
                }],
                conflicting: vec![RepeatedRow {
                    first: 0,
                    repeated: 2
                }]
            }
        );
    }

    #[test]
    fn unique_input_has_no_duplicates() {
        assert_eq!(
            conflicting_import_rows(&[1, 2], |r| *r),
            DuplicateAudit {
                representatives: vec![0, 1],
                identical: vec![],
                conflicting: vec![]
            }
        );
    }

    #[test]
    fn empty_input_has_no_representative() {
        assert_eq!(
            conflicting_import_rows(&[] as &[u8], |r| *r),
            DuplicateAudit {
                representatives: vec![],
                identical: vec![],
                conflicting: vec![]
            }
        );
    }
}
