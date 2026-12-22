//! Fixed-size Bloom filter fed with caller-computed 64-bit hashes.

use core::fmt;

/// Why a [`BloomFilter`] configuration was rejected.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum BloomFilterError {
    /// The bit count was zero.
    ZeroBitCount,
    /// The hash count was zero.
    ZeroHashCount,
}

impl fmt::Display for BloomFilterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroBitCount => formatter.write_str("bloom filter bit count must be nonzero"),
            Self::ZeroHashCount => formatter.write_str("bloom filter hash count must be nonzero"),
        }
    }
}

impl std::error::Error for BloomFilterError {}

/// Probabilistic membership set over pre-hashed keys.
///
/// The caller hashes keys to `u64`; this type never hashes bytes itself,
/// because `std`'s `DefaultHasher` output is not stable across runs or
/// releases and must not back a persisted filter. Positions use double
/// hashing: with `a = hash` and odd stride `b = (hash >> 32) | 1`,
/// position `i` is `(a + i * b) % bit_count`, computed in `u128`.
/// A lookup can return a false positive but never a false negative.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BloomFilter {
    bits: Vec<u64>,
    bit_count: usize,
    hash_count: usize,
}

impl BloomFilter {
    /// Create an empty filter with `bit_count` bits probed `hash_count`
    /// times per key.
    ///
    /// # Errors
    /// Returns [`BloomFilterError::ZeroBitCount`] or
    /// [`BloomFilterError::ZeroHashCount`] when either size is zero.
    pub fn new(bit_count: usize, hash_count: usize) -> Result<Self, BloomFilterError> {
        if bit_count == 0 {
            return Err(BloomFilterError::ZeroBitCount);
        }
        if hash_count == 0 {
            return Err(BloomFilterError::ZeroHashCount);
        }
        let words = bit_count.saturating_add(63) / 64;
        Ok(Self {
            bits: vec![0; words],
            bit_count,
            hash_count,
        })
    }

    fn position(&self, hash: u64, probe: usize) -> usize {
        let stride = u128::from((hash >> 32) as u32) | 1;
        let offset = u128::from(hash).saturating_add(
            u128::try_from(probe)
                .unwrap_or(u128::MAX)
                .saturating_mul(stride),
        );
        let divisor = u128::try_from(self.bit_count).unwrap_or(u128::MAX);
        let remainder = offset.checked_rem(divisor).unwrap_or(0);
        usize::try_from(remainder).unwrap_or(usize::MAX)
    }

    /// Record `hash` in the filter.
    pub fn insert_hash(&mut self, hash: u64) {
        for probe in 0..self.hash_count {
            let position = self.position(hash, probe);
            if let Some(word) = self.bits.get_mut(position / 64) {
                *word |= 1_u64 << (position % 64);
            }
        }
    }

    /// Return whether `hash` may have been inserted.
    #[must_use]
    pub fn may_contain_hash(&self, hash: u64) -> bool {
        (0..self.hash_count).all(|probe| {
            let position = self.position(hash, probe);
            self.bits
                .get(position / 64)
                .is_some_and(|word| word & (1_u64 << (position % 64)) != 0)
        })
    }

    /// Return the number of set bits.
    #[must_use]
    pub fn set_bits(&self) -> usize {
        self.bits.iter().fold(0_usize, |total, word| {
            total.saturating_add(usize::try_from(word.count_ones()).unwrap_or(usize::MAX))
        })
    }

    /// Return the configured bit count.
    #[must_use]
    pub const fn bit_count(&self) -> usize {
        self.bit_count
    }

    /// Return the configured probes per key.
    #[must_use]
    pub const fn hash_count(&self) -> usize {
        self.hash_count
    }

    /// Return the fill ratio in basis points (`10_000` is fully set),
    /// a rough saturation signal: false positives grow with fill.
    #[must_use]
    pub fn fill_bp(&self) -> u32 {
        let filled = u128::try_from(self.set_bits())
            .unwrap_or(u128::MAX)
            .saturating_mul(10_000);
        let divisor = u128::try_from(self.bit_count).unwrap_or(u128::MAX);
        let ratio = filled.checked_div(divisor).unwrap_or(0);
        u32::try_from(ratio).unwrap_or(u32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn filter(bit_count: usize, hash_count: usize) -> BloomFilter {
        BloomFilter::new(bit_count, hash_count).expect("valid filter config")
    }

    #[test]
    fn zero_sizes_are_rejected() {
        assert_eq!(BloomFilter::new(0, 3), Err(BloomFilterError::ZeroBitCount));
        assert_eq!(
            BloomFilter::new(64, 0),
            Err(BloomFilterError::ZeroHashCount)
        );
    }

    #[test]
    fn empty_filter_contains_nothing() {
        let empty = filter(128, 3);
        assert!(!empty.may_contain_hash(0));
        assert!(!empty.may_contain_hash(u64::MAX));
        assert_eq!(empty.set_bits(), 0);
        assert_eq!(empty.fill_bp(), 0);
        assert_eq!(empty.bit_count(), 128);
        assert_eq!(empty.hash_count(), 3);
    }

    #[test]
    fn inserted_hashes_are_always_found() {
        let mut bloom = filter(1024, 4);
        for hash in [0_u64, 1, 42, 0xDEAD_BEEF_1234_5678, u64::MAX] {
            bloom.insert_hash(hash);
        }
        for hash in [0_u64, 1, 42, 0xDEAD_BEEF_1234_5678, u64::MAX] {
            assert!(bloom.may_contain_hash(hash), "hash {hash} lost");
        }
    }

    #[test]
    fn positions_follow_the_documented_double_hashing() {
        // hash 10, bit_count 100: stride (10 >> 32) | 1 == 1, so the
        // probes land on exactly bits 10, 11 and 12 of word 0.
        let mut bloom = filter(100, 3);
        bloom.insert_hash(10);
        assert_eq!(bloom.bits[0], (1_u64 << 10) | (1 << 11) | (1 << 12));
        assert_eq!(bloom.set_bits(), 3);
        // hash 2^33: stride is high half 2 | 1 == 3, and 2^33 % 100 == 92,
        // so probes land on bits 92, 95 and 98 — word 1 bits 28, 31, 34.
        let mut strided = filter(100, 3);
        strided.insert_hash(2_u64 << 32);
        assert_eq!(strided.bits[0], 0);
        assert_eq!(strided.bits[1], (1_u64 << 28) | (1 << 31) | (1 << 34));
    }

    #[test]
    fn reinserting_the_same_hash_sets_no_new_bits() {
        let mut bloom = filter(256, 5);
        bloom.insert_hash(7);
        let after_first = bloom.set_bits();
        bloom.insert_hash(7);
        assert_eq!(bloom.set_bits(), after_first);
    }

    #[test]
    fn many_inserts_saturate_a_small_filter() {
        let mut bloom = filter(64, 3);
        for hash in 0_u64..512 {
            bloom.insert_hash(hash.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        }
        assert_eq!(bloom.set_bits(), 64);
        assert_eq!(bloom.fill_bp(), 10_000);
        assert!(bloom.may_contain_hash(123_456_789));
    }

    #[test]
    fn fill_bp_reports_partial_fill() {
        let mut bloom = filter(100, 1);
        bloom.insert_hash(0);
        assert_eq!(bloom.set_bits(), 1);
        assert_eq!(bloom.fill_bp(), 100);
    }
}
