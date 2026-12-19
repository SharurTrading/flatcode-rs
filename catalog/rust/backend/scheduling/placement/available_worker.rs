//! Capability filtering before best-fit worker selection.
use std::collections::BTreeSet;
use std::num::NonZeroU64;

/// Returns the input index of the eligible worker with the least capacity
/// remaining after dispatch. Each worker supplies (remaining capacity, labels).
#[must_use]
pub fn available_worker<L: Ord>(
    workers: &[(u64, BTreeSet<L>)],
    requirements: &BTreeSet<L>,
    cost: NonZeroU64,
) -> Option<usize> {
    workers
        .iter()
        .enumerate()
        .filter_map(|(index, (remaining, labels))| {
            let leftover = remaining.checked_sub(cost.get())?;
            requirements.is_subset(labels).then_some((index, leftover))
        })
        .min_by_key(|&(_, remaining)| remaining)
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_capabilities_before_minimizing_remaining_capacity() {
        let workers = [
            (3, BTreeSet::from(["linux"])),
            (8, BTreeSet::from(["linux", "gpu"])),
            (5, BTreeSet::from(["linux", "gpu"])),
        ];
        assert_eq!(
            available_worker(&workers, &BTreeSet::from(["gpu"]), NonZeroU64::MIN),
            Some(2)
        );
    }
    #[test]
    fn chooses_first_exact_fit() {
        let workers: [(u64, BTreeSet<&str>); 0] = [];
        assert_eq!(
            available_worker(&workers, &BTreeSet::new(), NonZeroU64::MIN),
            None
        );
        let workers = [(1, BTreeSet::<&str>::new()), (1, BTreeSet::new())];
        assert_eq!(
            available_worker(&workers, &BTreeSet::new(), NonZeroU64::MIN),
            Some(0)
        );
    }
    #[test]
    fn cannot_overcommit_or_ignore_missing_capabilities() {
        let workers = [(0, BTreeSet::from(["gpu"])), (8, BTreeSet::from(["cpu"]))];
        assert_eq!(
            available_worker(&workers, &BTreeSet::from(["gpu"]), NonZeroU64::MIN),
            None
        );
    }
}
