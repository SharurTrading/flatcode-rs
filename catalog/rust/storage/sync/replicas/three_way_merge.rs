//! Conflict-aware merging of offline changes against a common base.

/// A resolved value, or both incompatible edits needing a caller decision.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ThreeWayMerge<T> {
    /// A value (including a deletion when T is Option).
    Resolved(T),
    /// Both changed differently from the shared base.
    Conflict {
        /// Local edit.
        local: T,
        /// Remote edit.
        remote: T,
    },
}

/// Merges two values with an explicit common base, including optional deletions.
#[must_use]
pub fn three_way_merge<T: Eq>(base: &T, local: T, remote: T) -> ThreeWayMerge<T> {
    if local == remote || &remote == base {
        ThreeWayMerge::Resolved(local)
    } else if &local == base {
        ThreeWayMerge::Resolved(remote)
    } else {
        ThreeWayMerge::Conflict { local, remote }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_when_one_side_changes_or_both_sides_agree() {
        assert_eq!(three_way_merge(&1, 2, 1), ThreeWayMerge::Resolved(2));
        assert_eq!(three_way_merge(&1, 1, 2), ThreeWayMerge::Resolved(2));
        assert_eq!(three_way_merge(&1, 2, 2), ThreeWayMerge::Resolved(2));
    }

    #[test]
    fn resolves_deletion_when_remote_is_unchanged() {
        assert_eq!(
            three_way_merge(&Some(1), None, Some(1)),
            ThreeWayMerge::Resolved(None)
        );
    }

    #[test]
    fn reports_conflicting_deletion_and_update() {
        assert_eq!(
            three_way_merge(&Some(1), None, Some(2)),
            ThreeWayMerge::Conflict {
                local: None,
                remote: Some(2)
            }
        );
    }
}
