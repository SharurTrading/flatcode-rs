//! Plan segment fetches from a checkpoint negotiation between replicas.

pub use crate::checkpoint_negotiation::{Negotiation, negotiate_checkpoint};
pub use crate::segment_index::{SegmentIndex, SegmentInfo};

/// What a replica should fetch to converge with a remote's segments.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SyncPlan<I> {
    /// The replicas agree up to `seq`; fetch the remote segments
    /// holding anything after it, oldest first.
    Common {
        /// The agreed checkpoint sequence.
        seq: u64,
        /// Remote segments whose last sequence is greater than `seq`.
        /// The first may start at or before `seq`; a segment is the
        /// smallest fetch unit, so some covered sequences may repeat.
        fetch_segments: Vec<I>,
    },
    /// The chains diverged at `at_seq`; nothing is fetched until the
    /// caller resolves the fork, because copying remote segments over
    /// a divergent history would silently destroy one side of it.
    Fork {
        /// The first sequence whose hashes disagree.
        at_seq: u64,
    },
    /// The chains share no checkpoint; fetch every remote segment.
    NoCommon {
        /// All remote segments, oldest first.
        fetch_segments: Vec<I>,
    },
}

/// Negotiate a common checkpoint and turn it into a segment fetch plan.
///
/// `local` and `remote` are ascending `(sequence, hash)` checkpoint
/// chains, as `negotiate_checkpoint` expects, and `remote_segments` is
/// the remote's contiguous segment directory over the same sequence
/// space. On a common checkpoint, every remote segment whose last
/// sequence is greater than the agreed sequence must be fetched; with
/// no common checkpoint the safe plan is all of them; on a fork the
/// plan fetches nothing and reports where the histories split.
///
/// The segment directory has no iterate-all operation: its full
/// contents are recovered from `segments_before(u64::MAX)`, which
/// yields every segment ending below `u64::MAX`, plus the one segment
/// that can contain `u64::MAX` itself when it ends exactly there.
///
/// ```
/// use app_components::checkpoint_sync_planner::{SegmentIndex, SegmentInfo, SyncPlan, plan_sync};
/// let mut remote = SegmentIndex::new();
/// assert!(remote.append_segment(SegmentInfo::new("s1", 1, 10, 100)).is_ok());
/// assert!(remote.append_segment(SegmentInfo::new("s2", 11, 20, 100)).is_ok());
/// let local = [(5_u64, 50_u64)];
/// let remote_chain = [(5_u64, 50_u64), (15, 150)];
/// assert_eq!(
///     plan_sync(&local, &remote_chain, &remote),
///     SyncPlan::Common { seq: 5, fetch_segments: vec!["s1", "s2"] }
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[must_use]
pub fn plan_sync<I: Clone>(
    local: &[(u64, u64)],
    remote: &[(u64, u64)],
    remote_segments: &SegmentIndex<I>,
) -> SyncPlan<I> {
    match negotiate_checkpoint(local, remote) {
        Negotiation::Common { seq, .. } => SyncPlan::Common {
            seq,
            fetch_segments: segments_after(remote_segments, seq),
        },
        Negotiation::Fork { at_seq, .. } => SyncPlan::Fork { at_seq },
        Negotiation::NoCommonCheckpoint => SyncPlan::NoCommon {
            fetch_segments: all_segments(remote_segments)
                .iter()
                .map(|segment| segment.id.clone())
                .collect(),
        },
    }
}

/// Return ids of segments whose last sequence is greater than `seq`.
fn segments_after<I: Clone>(index: &SegmentIndex<I>, seq: u64) -> Vec<I> {
    all_segments(index)
        .iter()
        .filter(|segment| segment.last_sequence > seq)
        .map(|segment| segment.id.clone())
        .collect()
}

/// Recover every segment in order through the directory's public queries.
fn all_segments<I: Clone>(index: &SegmentIndex<I>) -> Vec<&SegmentInfo<I>> {
    let mut segments: Vec<&SegmentInfo<I>> = index.segments_before(u64::MAX).iter().collect();
    // Only a final segment ending exactly at u64::MAX is missing above.
    if let Some(last) = index.segment_for(u64::MAX)
        && last.last_sequence == u64::MAX
    {
        segments.push(last);
    }
    segments
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_checkpoint_fetches_only_segments_after_it() {
        let local = [(10_u64, 1_u64), (20, 2)];
        let remote = [(10_u64, 1_u64), (20, 2), (30, 3)];
        assert_eq!(
            plan_sync(&local, &remote, &segments()),
            SyncPlan::Common {
                seq: 20,
                fetch_segments: vec!["s3"]
            }
        );
    }

    #[test]
    fn common_checkpoint_inside_a_segment_fetches_that_segment() {
        let local = [(15_u64, 7_u64)];
        let remote = [(15_u64, 7_u64), (30, 3)];
        assert_eq!(
            plan_sync(&local, &remote, &segments()),
            SyncPlan::Common {
                seq: 15,
                fetch_segments: vec!["s2", "s3"]
            }
        );
    }

    #[test]
    fn fully_caught_up_replica_fetches_nothing() {
        let chain = [(10_u64, 1_u64), (30, 3)];
        assert_eq!(
            plan_sync(&chain, &chain, &segments()),
            SyncPlan::Common {
                seq: 30,
                fetch_segments: Vec::new()
            }
        );
    }

    #[test]
    fn fork_fetches_nothing_and_reports_the_split() {
        let local = [(10_u64, 1_u64), (20, 999)];
        let remote = [(10_u64, 1_u64), (20, 2), (30, 3)];
        assert_eq!(
            plan_sync(&local, &remote, &segments()),
            SyncPlan::Fork { at_seq: 20 }
        );
    }

    #[test]
    fn no_common_checkpoint_fetches_every_segment() {
        let local = [(100_u64, 1_u64)];
        let remote = [(10_u64, 1_u64), (30, 3)];
        assert_eq!(
            plan_sync(&local, &remote, &segments()),
            SyncPlan::NoCommon {
                fetch_segments: vec!["s1", "s2", "s3"]
            }
        );
        assert_eq!(
            plan_sync(&[], &remote, &segments()),
            SyncPlan::NoCommon {
                fetch_segments: vec!["s1", "s2", "s3"]
            }
        );
    }

    #[test]
    fn empty_remote_directory_plans_empty_fetches() {
        let empty: SegmentIndex<&'static str> = SegmentIndex::new();
        let chain = [(10_u64, 1_u64)];
        assert_eq!(
            plan_sync(&chain, &chain, &empty),
            SyncPlan::Common {
                seq: 10,
                fetch_segments: Vec::new()
            }
        );
        assert_eq!(
            plan_sync(&[], &chain, &empty),
            SyncPlan::NoCommon {
                fetch_segments: Vec::new()
            }
        );
    }

    #[test]
    fn segments_may_start_above_the_common_checkpoint() {
        let mut index = SegmentIndex::new();
        index
            .append_segment(SegmentInfo::new("late", 50, 60, 10))
            .expect("offset segment");
        let local = [(10_u64, 1_u64)];
        let remote = [(10_u64, 1_u64), (60, 6)];
        assert_eq!(
            plan_sync(&local, &remote, &index),
            SyncPlan::Common {
                seq: 10,
                fetch_segments: vec!["late"]
            }
        );
    }

    fn segments() -> SegmentIndex<&'static str> {
        let mut index = SegmentIndex::new();
        index
            .append_segment(SegmentInfo::new("s1", 1, 10, 100))
            .expect("first segment");
        index
            .append_segment(SegmentInfo::new("s2", 11, 20, 100))
            .expect("second segment");
        index
            .append_segment(SegmentInfo::new("s3", 21, 30, 100))
            .expect("third segment");
        index
    }
}
