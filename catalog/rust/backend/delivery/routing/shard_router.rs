//! Deterministic shard selection from caller-supplied hashes.

/// Mixing constant from the splitmix64 finalizer family.
const MIX_MULTIPLIER: u64 = 0x9E37_79B9_7F4A_7C15;

/// Maps a hash onto `shard_count` shards by remainder.
///
/// Returns `None` when `shard_count` is zero. Distribution quality
/// depends on the caller supplying a well-distributed `hash`.
#[must_use]
pub fn shard_for_hash(hash: u64, shard_count: usize) -> Option<usize> {
    let count = u64::try_from(shard_count).ok()?;
    let remainder = hash.checked_rem(count)?;
    usize::try_from(remainder).ok()
}

/// Scores one shard for rendezvous selection.
fn shard_score(key_hash: u64, shard_hash: u64) -> u64 {
    let mixed = (key_hash ^ shard_hash).wrapping_mul(MIX_MULTIPLIER);
    let high = mixed.checked_shr(32).unwrap_or(0);
    mixed ^ high
}

/// Picks a shard by highest-random-weight (rendezvous) hashing.
///
/// Each shard is scored by mixing `key_hash` with its own hash; the
/// highest score wins and ties go to the lowest index. Removing a
/// shard only remaps keys that shard owned. Returns `None` when
/// `shard_hashes` is empty. The caller supplies well-distributed
/// hashes for both keys and shards.
#[must_use]
pub fn rendezvous_shard(key_hash: u64, shard_hashes: &[u64]) -> Option<usize> {
    let mut best: Option<(usize, u64)> = None;
    for (index, &shard_hash) in shard_hashes.iter().enumerate() {
        let score = shard_score(key_hash, shard_hash);
        match best {
            Some((_, best_score)) if score <= best_score => {}
            _ => best = Some((index, score)),
        }
    }
    best.map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    // With key 0: shard 1 scores 0x9E37_79B9_E17D_05AC, shard 2 scores
    // 0x3C6E_F372_C2FA_0B58 and shard 0 scores 0, so shard hash 1 wins.
    #[test]
    fn remainder_routing_maps_hashes_into_range() {
        assert_eq!(shard_for_hash(10, 3), Some(1));
        assert_eq!(shard_for_hash(9, 3), Some(0));
        assert_eq!(shard_for_hash(0, 4), Some(0));
        assert_eq!(shard_for_hash(u64::MAX, 1), Some(0));
        assert_eq!(shard_for_hash(u64::MAX, 2), Some(1));
    }

    #[test]
    fn remainder_routing_rejects_zero_shards() {
        assert_eq!(shard_for_hash(0, 0), None);
        assert_eq!(shard_for_hash(42, 0), None);
    }

    #[test]
    fn rendezvous_picks_a_deterministic_winner() {
        assert_eq!(rendezvous_shard(0, &[0, 1, 2]), Some(1));
        assert_eq!(rendezvous_shard(0, &[0, 1, 2]), Some(1));
        assert_eq!(rendezvous_shard(123, &[7]), Some(0));
    }

    #[test]
    fn removing_the_winning_shard_remaps_to_the_runner_up() {
        assert_eq!(rendezvous_shard(0, &[0, 1, 2]), Some(1));
        // Shard hash 1 removed: hash 2 (now at index 1) was runner-up.
        assert_eq!(rendezvous_shard(0, &[0, 2]), Some(1));
    }

    #[test]
    fn removing_a_losing_shard_keeps_the_winner() {
        assert_eq!(rendezvous_shard(0, &[1, 2]), Some(0));
        assert_eq!(rendezvous_shard(0, &[0, 1]), Some(1));
    }

    #[test]
    fn rendezvous_ties_go_to_the_lowest_index() {
        assert_eq!(rendezvous_shard(9, &[5, 5, 5]), Some(0));
        assert_eq!(rendezvous_shard(0, &[]), None);
    }
}
