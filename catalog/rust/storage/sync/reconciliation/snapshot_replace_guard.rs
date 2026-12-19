//! Reject old or inconsistent snapshots before replacing authoritative state.
/// Replaces current state on a newer revision and returns true. An equal
/// revision with equal content is idempotent and returns false.
/// # Errors
/// Returns the incoming snapshot for older revisions or conflicting equal revisions.
pub fn snapshot_replace_guard<T: Eq>(
    current: &mut (u64, T),
    incoming: (u64, T),
) -> Result<bool, (u64, T)> {
    match incoming.0.cmp(&current.0) {
        std::cmp::Ordering::Greater => {
            *current = incoming;
            Ok(true)
        }
        std::cmp::Ordering::Equal if incoming.1 == current.1 => Ok(false),
        _ => Err(incoming),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn newer_snapshot_replaces_entire_content() {
        let mut current = (1, vec![1, 2]);
        assert_eq!(snapshot_replace_guard(&mut current, (2, vec![3])), Ok(true));
        assert_eq!(current, (2, vec![3]));
    }
    #[test]
    fn identical_snapshot_at_max_revision_is_idempotent() {
        let mut current = (u64::MAX, vec![1]);
        assert_eq!(
            snapshot_replace_guard(&mut current, (u64::MAX, vec![1])),
            Ok(false)
        );
    }
    #[test]
    fn stale_or_conflicting_revision_leaves_current_snapshot() {
        let mut current = (4, vec![1]);
        assert_eq!(
            snapshot_replace_guard(&mut current, (3, vec![2])),
            Err((3, vec![2]))
        );
        assert_eq!(
            snapshot_replace_guard(&mut current, (4, vec![2])),
            Err((4, vec![2]))
        );
        assert_eq!(current, (4, vec![1]));
    }
}
