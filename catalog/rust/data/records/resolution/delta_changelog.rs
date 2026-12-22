//! Build minimal typed changelogs from ordered revision records.
//!
//! ```rust
//! use app_components::delta_changelog::build_changelog;
//!
//! let rows = [
//!     (1_u64, 1_u64, Some("draft")),
//!     (1, 2, Some("draft")),
//!     (1, 3, Some("sent")),
//!     (1, 4, None),
//! ];
//! assert_eq!(
//!     build_changelog(&rows),
//!     Ok(vec![
//!         app_components::delta_changelog::ChangeEvent::Inserted {
//!             key: &1,
//!             revision: 1,
//!             value: &"draft"
//!         },
//!         app_components::delta_changelog::ChangeEvent::Updated {
//!             key: &1,
//!             revision: 3,
//!             from: &"draft",
//!             to: &"sent"
//!         },
//!         app_components::delta_changelog::ChangeEvent::Deleted {
//!             key: &1,
//!             revision: 4,
//!             previous: &"sent"
//!         },
//!     ])
//! );
//! ```

use std::{
    collections::{BTreeMap, btree_map::Entry},
    error::Error,
    fmt,
};

/// One effective state transition emitted by [`build_changelog`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeEvent<K, V> {
    /// Record appeared for the first time or after a deletion.
    Inserted {
        /// Record key.
        key: K,
        /// Revision of the insertion.
        revision: u64,
        /// Newly inserted value.
        value: V,
    },
    /// Live record changed value.
    Updated {
        /// Record key.
        key: K,
        /// Revision of the update.
        revision: u64,
        /// Prior live value.
        from: V,
        /// New live value.
        to: V,
    },
    /// Live record was deleted by a tombstone.
    Deleted {
        /// Record key.
        key: K,
        /// Revision of the tombstone.
        revision: u64,
        /// Prior live value before deletion.
        previous: V,
    },
}

/// Error raised when input rows violate per-key monotonic revision order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangelogOrderError {
    /// Zero-based index of the offending input row.
    pub index: usize,
    /// Last accepted revision for the same key.
    pub previous_revision: u64,
    /// Out-of-order or duplicate revision encountered.
    pub actual_revision: u64,
}

impl fmt::Display for ChangelogOrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "row {}: revision {} is not greater than previous revision {}",
            self.index, self.actual_revision, self.previous_revision
        )
    }
}

impl Error for ChangelogOrderError {}

/// Converts `(key, revision, Option<value>)` events into minimal effective
/// transitions without cloning keys, suppressing no-op updates and redundant deletes.
///
/// # Errors
/// Returns [`ChangelogOrderError`] if any key receives a revision less than or
/// equal to its previously seen revision.
pub fn build_changelog<'a, K: Ord, V: Eq>(
    events: &'a [(K, u64, Option<V>)],
) -> Result<Vec<ChangeEvent<&'a K, &'a V>>, ChangelogOrderError> {
    let mut state: BTreeMap<&'a K, (u64, Option<&'a V>)> = BTreeMap::new();
    let mut log = Vec::new();

    for (index, (key, revision, payload)) in events.iter().enumerate() {
        match state.entry(key) {
            Entry::Occupied(mut occupied) => {
                let (prev_rev, prev_val) = *occupied.get();
                if *revision <= prev_rev {
                    return Err(ChangelogOrderError {
                        index,
                        previous_revision: prev_rev,
                        actual_revision: *revision,
                    });
                }
                match (prev_val, payload.as_ref()) {
                    (None, Some(value)) => log.push(ChangeEvent::Inserted {
                        key,
                        revision: *revision,
                        value,
                    }),
                    (Some(from), Some(to)) if from != to => log.push(ChangeEvent::Updated {
                        key,
                        revision: *revision,
                        from,
                        to,
                    }),
                    (Some(previous), None) => log.push(ChangeEvent::Deleted {
                        key,
                        revision: *revision,
                        previous,
                    }),
                    (None, None) | (Some(_), Some(_)) => {}
                }
                occupied.insert((*revision, payload.as_ref()));
            }
            Entry::Vacant(vacant) => {
                if let Some(value) = payload.as_ref() {
                    log.push(ChangeEvent::Inserted {
                        key,
                        revision: *revision,
                        value,
                    });
                }
                vacant.insert((*revision, payload.as_ref()));
            }
        }
    }

    Ok(log)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_noop_updates_and_redundant_deletes_and_handles_recreation() {
        let rows = [
            (1, 0, None),
            (1, 1, Some("a")),
            (2, 0, Some("x")),
            (1, 2, Some("a")),
            (1, 3, Some("b")),
            (1, 4, None),
            (1, 5, None),
            (1, 6, Some("c")),
        ];
        assert_eq!(
            build_changelog(&rows),
            Ok(vec![
                ChangeEvent::Inserted {
                    key: &1,
                    revision: 1,
                    value: &"a"
                },
                ChangeEvent::Inserted {
                    key: &2,
                    revision: 0,
                    value: &"x"
                },
                ChangeEvent::Updated {
                    key: &1,
                    revision: 3,
                    from: &"a",
                    to: &"b"
                },
                ChangeEvent::Deleted {
                    key: &1,
                    revision: 4,
                    previous: &"b"
                },
                ChangeEvent::Inserted {
                    key: &1,
                    revision: 6,
                    value: &"c"
                },
            ])
        );
        let empty: [(u64, u64, Option<&str>); 0] = [];
        assert_eq!(build_changelog(&empty), Ok(vec![]));
    }

    #[test]
    fn rejects_duplicate_and_decreasing_revisions_for_same_key() {
        let dup = [(1, 10, Some("a")), (2, 1, Some("x")), (1, 10, Some("b"))];
        assert_eq!(
            build_changelog(&dup),
            Err(ChangelogOrderError {
                index: 2,
                previous_revision: 10,
                actual_revision: 10,
            })
        );
        let dec = [(1, 10, Some("a")), (1, 9, Some("b"))];
        assert_eq!(
            build_changelog(&dec),
            Err(ChangelogOrderError {
                index: 1,
                previous_revision: 10,
                actual_revision: 9,
            })
        );
    }
}
