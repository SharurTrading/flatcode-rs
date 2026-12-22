//! Sparse sequence-to-offset index over an append-only commit journal.

use core::fmt;

/// Why recording a commit or creating a [`CommitIndex`] failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CommitIndexError {
    /// The stride was zero.
    ZeroStride,
    /// A sequence was not strictly greater than every recorded one
    /// (sequences start at 1, so sequence 0 is always out of order).
    OutOfOrder {
        /// The rejected sequence.
        seq: u64,
        /// The highest sequence recorded so far.
        latest_seq: u64,
    },
    /// An offset was below the previous commit's offset.
    OffsetRegressed {
        /// The rejected offset.
        offset: u64,
        /// The previous commit's offset.
        last_offset: u64,
    },
}

impl fmt::Display for CommitIndexError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroStride => formatter.write_str("commit index stride must be nonzero"),
            Self::OutOfOrder { seq, latest_seq } => write!(
                formatter,
                "commit sequence {seq} is not after latest recorded sequence {latest_seq}"
            ),
            Self::OffsetRegressed {
                offset,
                last_offset,
            } => write!(
                formatter,
                "commit offset {offset} regressed below previous offset {last_offset}"
            ),
        }
    }
}

impl std::error::Error for CommitIndexError {}

/// Index that stores the journal offset of every `stride`-th commit.
///
/// Call [`CommitIndex::record`] for every commit in increasing sequence
/// order (sequences start at 1); only commits with
/// `(seq - 1) % stride == 0` are stored, so sequence 1 is always
/// indexed. A replay seeking sequence `n` starts scanning at
/// [`CommitIndex::offset_at_or_before`] and walks forward. Offsets must
/// be nondecreasing across all recorded commits.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitIndex {
    stride: u64,
    indexed: Vec<(u64, u64)>,
    latest_seq: u64,
    last_offset: u64,
}

impl CommitIndex {
    /// Create an empty index storing every `stride`-th commit.
    ///
    /// # Errors
    /// Returns [`CommitIndexError::ZeroStride`] when `stride` is zero.
    pub fn new(stride: u64) -> Result<Self, CommitIndexError> {
        if stride == 0 {
            return Err(CommitIndexError::ZeroStride);
        }
        Ok(Self {
            stride,
            indexed: Vec::new(),
            latest_seq: 0,
            last_offset: 0,
        })
    }

    /// Record one commit; stores it only when it lands on the stride.
    ///
    /// # Errors
    /// Returns [`CommitIndexError::OutOfOrder`] for a repeated or
    /// decreasing sequence, and [`CommitIndexError::OffsetRegressed`]
    /// for an offset below the previous commit's. A rejected commit
    /// changes nothing.
    pub fn record(&mut self, seq: u64, offset: u64) -> Result<(), CommitIndexError> {
        if seq <= self.latest_seq {
            return Err(CommitIndexError::OutOfOrder {
                seq,
                latest_seq: self.latest_seq,
            });
        }
        if self.latest_seq != 0 && offset < self.last_offset {
            return Err(CommitIndexError::OffsetRegressed {
                offset,
                last_offset: self.last_offset,
            });
        }
        self.latest_seq = seq;
        self.last_offset = offset;
        if seq.saturating_sub(1).is_multiple_of(self.stride) {
            self.indexed.push((seq, offset));
        }
        Ok(())
    }

    /// Return the greatest indexed `(seq, offset)` with `seq` at or
    /// before the requested sequence, or `None` before the first entry.
    #[must_use]
    pub fn offset_at_or_before(&self, seq: u64) -> Option<(u64, u64)> {
        let past = self
            .indexed
            .partition_point(|&(indexed_seq, _)| indexed_seq <= seq);
        past.checked_sub(1)
            .and_then(|index| self.indexed.get(index).copied())
    }

    /// Return the most recently stored `(seq, offset)`, if any.
    #[must_use]
    pub fn last_indexed(&self) -> Option<(u64, u64)> {
        self.indexed.last().copied()
    }

    /// Return how many commits are stored.
    #[must_use]
    pub fn indexed_count(&self) -> usize {
        self.indexed.len()
    }

    /// Return the highest recorded sequence, stored or not (0 if none).
    #[must_use]
    pub const fn latest_seq(&self) -> u64 {
        self.latest_seq
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recorded(stride: u64, commits: u64) -> CommitIndex {
        let mut index = CommitIndex::new(stride).expect("nonzero stride");
        for seq in 1..=commits {
            index
                .record(seq, seq.saturating_mul(100))
                .expect("in-order record");
        }
        index
    }

    #[test]
    fn zero_stride_is_rejected() {
        assert_eq!(CommitIndex::new(0), Err(CommitIndexError::ZeroStride));
    }

    #[test]
    fn only_stride_commits_are_stored_starting_at_sequence_one() {
        let index = recorded(3, 10);
        assert_eq!(index.indexed_count(), 4);
        assert_eq!(index.last_indexed(), Some((10, 1000)));
        assert_eq!(index.latest_seq(), 10);
    }

    #[test]
    fn lookup_between_strides_returns_the_earlier_entry() {
        let index = recorded(3, 10);
        assert_eq!(index.offset_at_or_before(6), Some((4, 400)));
        assert_eq!(index.offset_at_or_before(7), Some((7, 700)));
        assert_eq!(index.offset_at_or_before(99), Some((10, 1000)));
        assert_eq!(index.offset_at_or_before(1), Some((1, 100)));
    }

    #[test]
    fn lookup_before_the_first_entry_is_none() {
        let index = recorded(3, 5);
        assert_eq!(index.offset_at_or_before(0), None);
        let empty = CommitIndex::new(2).expect("nonzero stride");
        assert_eq!(empty.offset_at_or_before(10), None);
        assert_eq!(empty.last_indexed(), None);
        assert_eq!(empty.latest_seq(), 0);
    }

    #[test]
    fn out_of_order_and_duplicate_sequences_are_rejected() {
        let mut index = recorded(2, 3);
        assert_eq!(
            index.record(3, 999),
            Err(CommitIndexError::OutOfOrder {
                seq: 3,
                latest_seq: 3
            })
        );
        assert_eq!(
            index.record(1, 999),
            Err(CommitIndexError::OutOfOrder {
                seq: 1,
                latest_seq: 3
            })
        );
        assert_eq!(
            index.record(0, 0),
            Err(CommitIndexError::OutOfOrder {
                seq: 0,
                latest_seq: 3
            })
        );
        assert_eq!(index.latest_seq(), 3);
    }

    #[test]
    fn regressing_offsets_are_rejected_even_when_not_stored() {
        let mut index = CommitIndex::new(10).expect("nonzero stride");
        index.record(1, 500).expect("first commit");
        assert_eq!(
            index.record(2, 499),
            Err(CommitIndexError::OffsetRegressed {
                offset: 499,
                last_offset: 500
            })
        );
        index.record(2, 500).expect("equal offset is allowed");
        assert_eq!(index.indexed_count(), 1);
    }

    #[test]
    fn stride_one_stores_every_commit() {
        let index = recorded(1, 4);
        assert_eq!(index.indexed_count(), 4);
        assert_eq!(index.offset_at_or_before(3), Some((3, 300)));
    }
}
