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
    fn contract() {
        assert_eq!(three_way_merge(&1, 2, 1), ThreeWayMerge::Resolved(2));
        assert_eq!(three_way_merge(&1, 1, 2), ThreeWayMerge::Resolved(2));
        assert_eq!(three_way_merge(&1, 2, 2), ThreeWayMerge::Resolved(2));
        assert_eq!(
            three_way_merge(&Some(1), None, Some(1)),
            ThreeWayMerge::Resolved(None)
        );
        assert_eq!(
            three_way_merge(&Some(1), None, Some(2)),
            ThreeWayMerge::Conflict {
                local: None,
                remote: Some(2)
            }
        );
    }
}
