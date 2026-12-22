//! Deduplicate records by canonical key while tracking provenance and conflicts.
//!
//! ```rust
//! use app_components::canonical_dedup_report::canonical_dedup_report;
//!
//! let rows = [(1, "Acme ", 100), (2, "acme", 100), (3, "ACME", 250)];
//! let report = canonical_dedup_report(
//!     &rows,
//!     |r| r.1.trim().to_ascii_lowercase(),
//!     |r| r.2,
//! );
//! assert_eq!(report.canonical, []);
//! assert_eq!(report.conflicts.len(), 1);
//! assert_eq!(report.conflicts[0].positions, vec![0, 1, 2]);
//! ```

use std::collections::{BTreeMap, btree_map::Entry};

/// Clean canonical record with positions of all identical duplicates absorbed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CanonicalGroup<K, T> {
    /// Canonical deduplication key.
    pub key: K,
    /// Representative record (first occurrence).
    pub representative: T,
    /// Zero-based position of the representative row.
    pub representative_index: usize,
    /// Zero-based positions of identical duplicate rows absorbed into this entry.
    pub absorbed_indices: Vec<usize>,
}

/// Group sharing a canonical key whose payloads disagreed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DedupConflict<K> {
    /// Conflicting canonical key.
    pub key: K,
    /// All zero-based row positions in input order belonging to this key.
    pub positions: Vec<usize>,
}

/// Complete deduplication summary preserving provenance and isolating conflicts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DedupReport<K, T> {
    /// Unambiguous canonical groups in ascending key order.
    pub canonical: Vec<CanonicalGroup<K, T>>,
    /// Conflicting key groups quarantined for caller resolution.
    pub conflicts: Vec<DedupConflict<K>>,
}

/// Groups records by `canonical_key`. Equal payloads (by `payload`) merge
/// cleanly with provenance; disagreeing payloads are quarantined intact.
#[must_use]
pub fn canonical_dedup_report<'a, T, K: Ord, P: Eq>(
    rows: &'a [T],
    mut canonical_key: impl FnMut(&'a T) -> K,
    mut payload: impl FnMut(&'a T) -> P,
) -> DedupReport<K, &'a T> {
    struct Accum<'a, T, P> {
        first_idx: usize,
        first_row: &'a T,
        first_payload: P,
        absorbed: Vec<usize>,
        conflict: bool,
    }

    let mut groups: BTreeMap<K, Accum<'a, T, P>> = BTreeMap::new();
    for (idx, row) in rows.iter().enumerate() {
        let key = canonical_key(row);
        let pay = payload(row);
        match groups.entry(key) {
            Entry::Occupied(mut occupied) => {
                let entry = occupied.get_mut();
                if pay != entry.first_payload {
                    entry.conflict = true;
                }
                entry.absorbed.push(idx);
            }
            Entry::Vacant(vacant) => {
                vacant.insert(Accum {
                    first_idx: idx,
                    first_row: row,
                    first_payload: pay,
                    absorbed: Vec::new(),
                    conflict: false,
                });
            }
        }
    }

    let mut canonical = Vec::new();
    let mut conflicts = Vec::new();
    for (key, acc) in groups {
        if acc.conflict {
            let mut positions = Vec::with_capacity(acc.absorbed.len().saturating_add(1));
            positions.push(acc.first_idx);
            positions.extend(acc.absorbed);
            conflicts.push(DedupConflict { key, positions });
        } else {
            canonical.push(CanonicalGroup {
                key,
                representative: acc.first_row,
                representative_index: acc.first_idx,
                absorbed_indices: acc.absorbed,
            });
        }
    }

    DedupReport {
        canonical,
        conflicts,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_identical_normalized_duplicates_and_tracks_absorbed_positions() {
        let rows = [("A ", 10), ("b", 20), ("a", 10)];
        let report = canonical_dedup_report(&rows, |r| r.0.trim().to_ascii_lowercase(), |r| r.1);
        assert_eq!(report.conflicts, []);
        assert_eq!(report.canonical.len(), 2);
        assert_eq!(report.canonical[0].key, "a");
        assert_eq!(report.canonical[0].representative_index, 0);
        assert_eq!(report.canonical[0].absorbed_indices, vec![2]);
        assert_eq!(report.canonical[1].key, "b");
        assert_eq!(report.canonical[1].absorbed_indices, []);

        let empty: [(&str, i32); 0] = [];
        let empty_report = canonical_dedup_report(&empty, |r| r.0, |r| r.1);
        assert_eq!(empty_report.canonical, []);
        assert_eq!(empty_report.conflicts, []);
    }

    #[test]
    fn later_matching_row_never_heals_a_conflicting_canonical_key() {
        let rows = [
            ("SKU-1", 100),
            ("sku-1", 105),
            ("Sku-1", 100),
            ("sku-2", 50),
        ];
        let report = canonical_dedup_report(&rows, |r| r.0.to_ascii_lowercase(), |r| r.1);
        assert_eq!(report.canonical.len(), 1);
        assert_eq!(report.canonical[0].key, "sku-2");
        assert_eq!(
            report.conflicts,
            vec![DedupConflict {
                key: "sku-1".to_owned(),
                positions: vec![0, 1, 2],
            }]
        );
    }
}
