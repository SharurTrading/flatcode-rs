//! Deterministic import reconciliation against existing keyed records.

use std::collections::BTreeMap;

/// Which source contains more than one record for a key.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ReconcileError {
    /// Existing records contain duplicate keys.
    DuplicateExisting,
    /// Incoming records contain duplicate keys.
    DuplicateIncoming,
}

/// Proposed import effects; missing records require a caller deletion policy.
#[derive(Debug, Eq, PartialEq)]
pub struct RowReconciliation<'a, T> {
    /// Incoming records absent from existing state.
    pub inserts: Vec<&'a T>,
    /// Existing and incoming pairs that differ.
    pub updates: Vec<(&'a T, &'a T)>,
    /// Incoming records equal to existing state.
    pub unchanged: Vec<&'a T>,
    /// Existing records absent from the incoming data.
    pub missing: Vec<&'a T>,
}

fn keyed<'a, T, K: Ord>(
    rows: &'a [T],
    key: &mut impl FnMut(&'a T) -> K,
) -> Option<BTreeMap<K, &'a T>> {
    let mut indexed = BTreeMap::new();
    for row in rows {
        if indexed.insert(key(row), row).is_some() {
            return None;
        }
    }
    Some(indexed)
}

/// Plans inserts, updates, unchanged and missing records in ascending key order.
///
/// # Errors
///
/// Rejects duplicate keys in either input. No records are mutated.
pub fn reconcile_rows<'a, T: Eq, K: Ord>(
    existing: &'a [T],
    incoming: &'a [T],
    mut key: impl FnMut(&'a T) -> K,
) -> Result<RowReconciliation<'a, T>, ReconcileError> {
    let mut existing = keyed(existing, &mut key).ok_or(ReconcileError::DuplicateExisting)?;
    let incoming = keyed(incoming, &mut key).ok_or(ReconcileError::DuplicateIncoming)?;
    let mut result = RowReconciliation {
        inserts: Vec::new(),
        updates: Vec::new(),
        unchanged: Vec::new(),
        missing: Vec::new(),
    };
    for (key, row) in incoming {
        match existing.remove(&key) {
            Some(previous) if previous == row => result.unchanged.push(row),
            Some(previous) => result.updates.push((previous, row)),
            None => result.inserts.push(row),
        }
    }
    result.missing.extend(existing.into_values());
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_inserts_updates_unchanged_and_missing_rows() {
        let existing = [(3, "old"), (1, "same"), (2, "change")];
        let incoming = [(4, "new"), (2, "changed"), (1, "same")];
        let result = reconcile_rows(&existing, &incoming, |row| row.0)
            .expect("rows have unique keys on each side");
        assert_eq!(result.inserts, [&incoming[0]]);
        assert_eq!(result.updates, [(&existing[2], &incoming[1])]);
        assert_eq!(result.unchanged, [&incoming[2]]);
        assert_eq!(result.missing, [&existing[0]]);
    }

    #[test]
    fn rejects_duplicates_on_either_side() {
        let existing = [(3, "old"), (1, "same"), (2, "change")];
        let incoming = [(4, "new"), (2, "changed"), (1, "same")];
        assert_eq!(
            reconcile_rows(&existing, &[(1, "a"), (1, "b")], |row| row.0),
            Err(ReconcileError::DuplicateIncoming)
        );
        assert_eq!(
            reconcile_rows(&[(1, "a"), (1, "b")], &incoming, |row| row.0),
            Err(ReconcileError::DuplicateExisting)
        );
    }

    #[test]
    fn empty_incoming_rows_produce_no_inserts() {
        let existing = [(3, "old"), (1, "same"), (2, "change")];
        assert_eq!(
            reconcile_rows(&existing, &[], |row| row.0)
                .expect("rows have unique keys on each side")
                .inserts,
            [] as [&(i32, &str); 0]
        );
    }
}
