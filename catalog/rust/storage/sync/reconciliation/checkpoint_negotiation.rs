//! Find the highest checkpoint two replicas agree on, or the fork point.

/// Outcome of comparing two checkpoint chains.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Negotiation {
    /// Highest sequence present in both chains with an equal hash, with
    /// no mismatching common sequence below or above it.
    Common {
        /// The agreed sequence.
        seq: u64,
        /// The agreed hash at that sequence.
        hash: u64,
    },
    /// The chains share no sequence at all.
    NoCommonCheckpoint,
    /// The lowest sequence present in both chains whose hashes differ;
    /// the histories diverged at or before this sequence, even if some
    /// higher sequence happens to agree again.
    Fork {
        /// The first mismatching common sequence.
        at_seq: u64,
        /// The local hash at `at_seq`.
        local_hash: u64,
        /// The remote hash at `at_seq`.
        remote_hash: u64,
    },
}

/// Negotiate a common checkpoint between two replicas.
///
/// Both inputs list `(sequence, hash)` pairs sorted ascending by
/// sequence in the same sequence space. A two-pointer merge walks the
/// common sequences in ascending order: the first hash mismatch is a
/// [`Negotiation::Fork`]; with no mismatch the highest matched pair is
/// [`Negotiation::Common`]; with no common sequences (including either
/// input being empty) the result is
/// [`Negotiation::NoCommonCheckpoint`].
#[must_use]
pub fn negotiate_checkpoint(local: &[(u64, u64)], remote: &[(u64, u64)]) -> Negotiation {
    let mut highest_match: Option<(u64, u64)> = None;
    let (mut left, mut right) = (0_usize, 0_usize);
    while let (Some(&(local_seq, local_hash)), Some(&(remote_seq, remote_hash))) =
        (local.get(left), remote.get(right))
    {
        match local_seq.cmp(&remote_seq) {
            core::cmp::Ordering::Less => left = left.saturating_add(1),
            core::cmp::Ordering::Greater => right = right.saturating_add(1),
            core::cmp::Ordering::Equal => {
                if local_hash != remote_hash {
                    return Negotiation::Fork {
                        at_seq: local_seq,
                        local_hash,
                        remote_hash,
                    };
                }
                highest_match = Some((local_seq, local_hash));
                left = left.saturating_add(1);
                right = right.saturating_add(1);
            }
        }
    }
    match highest_match {
        Some((seq, hash)) => Negotiation::Common { seq, hash },
        None => Negotiation::NoCommonCheckpoint,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_chains_agree_on_the_highest_sequence() {
        let chain = [(1_u64, 10_u64), (2, 20), (3, 30)];
        assert_eq!(
            negotiate_checkpoint(&chain, &chain),
            Negotiation::Common { seq: 3, hash: 30 }
        );
    }

    #[test]
    fn fork_mid_chain_reports_the_first_mismatch() {
        let local = [(1_u64, 10_u64), (2, 20), (3, 30)];
        let remote = [(1_u64, 10_u64), (2, 99), (3, 30)];
        assert_eq!(
            negotiate_checkpoint(&local, &remote),
            Negotiation::Fork {
                at_seq: 2,
                local_hash: 20,
                remote_hash: 99
            }
        );
    }

    #[test]
    fn disjoint_sequences_have_no_common_checkpoint() {
        let local = [(1_u64, 10_u64), (3, 30)];
        let remote = [(2_u64, 20_u64), (4, 40)];
        assert_eq!(
            negotiate_checkpoint(&local, &remote),
            Negotiation::NoCommonCheckpoint
        );
    }

    #[test]
    fn empty_inputs_have_no_common_checkpoint() {
        let chain = [(1_u64, 10_u64)];
        assert_eq!(
            negotiate_checkpoint(&[], &chain),
            Negotiation::NoCommonCheckpoint
        );
        assert_eq!(
            negotiate_checkpoint(&chain, &[]),
            Negotiation::NoCommonCheckpoint
        );
        assert_eq!(
            negotiate_checkpoint(&[], &[]),
            Negotiation::NoCommonCheckpoint
        );
    }

    #[test]
    fn sparse_chains_agree_on_their_shared_sequences_only() {
        let local = [(1_u64, 10_u64), (5, 50), (9, 90)];
        let remote = [(3_u64, 30_u64), (5, 50), (7, 70)];
        assert_eq!(
            negotiate_checkpoint(&local, &remote),
            Negotiation::Common { seq: 5, hash: 50 }
        );
    }

    #[test]
    fn mismatch_at_the_first_common_sequence_forks_immediately() {
        let local = [(4_u64, 1_u64), (8, 2)];
        let remote = [(2_u64, 9_u64), (4, 3), (8, 2)];
        assert_eq!(
            negotiate_checkpoint(&local, &remote),
            Negotiation::Fork {
                at_seq: 4,
                local_hash: 1,
                remote_hash: 3
            }
        );
    }

    #[test]
    fn prefix_chain_agrees_on_the_shorter_chains_tip() {
        let local = [(1_u64, 10_u64), (2, 20)];
        let remote = [(1_u64, 10_u64), (2, 20), (3, 30), (4, 40)];
        assert_eq!(
            negotiate_checkpoint(&local, &remote),
            Negotiation::Common { seq: 2, hash: 20 }
        );
    }
}
