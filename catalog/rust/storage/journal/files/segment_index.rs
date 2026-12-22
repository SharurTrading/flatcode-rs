//! Contiguous journal segment directory with sequence lookup.

/// Metadata for one journal segment.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentInfo<I> {
    /// Caller-chosen segment identifier.
    pub id: I,
    /// First sequence stored in the segment.
    pub first_sequence: u64,
    /// Last sequence stored in the segment (inclusive).
    pub last_sequence: u64,
    /// Segment size in bytes.
    pub bytes: u64,
}

impl<I> SegmentInfo<I> {
    /// Create segment metadata from its fields.
    #[must_use]
    pub const fn new(id: I, first_sequence: u64, last_sequence: u64, bytes: u64) -> Self {
        Self {
            id,
            first_sequence,
            last_sequence,
            bytes,
        }
    }
}

/// Why appending a segment was rejected; carries the segment back.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SegmentError<I> {
    /// The segment's first sequence is after its last sequence.
    EmptyRange {
        /// The rejected segment.
        segment: SegmentInfo<I>,
    },
    /// The segment does not start exactly after the previous segment.
    NonContiguous {
        /// The rejected segment.
        segment: SegmentInfo<I>,
        /// The first sequence the segment was required to start at.
        expected_first: u64,
    },
}

/// Ordered directory of journal segments covering a contiguous
/// sequence range with no gaps or overlaps.
///
/// Pairs with the `journal_retention` component: once a checkpoint
/// makes a prefix of sequences deletable, [`SegmentIndex::segments_before`]
/// yields exactly the whole segments below a sequence, and
/// `deletable_segments` decides how many of the newest to retain.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentIndex<I> {
    segments: Vec<SegmentInfo<I>>,
}

impl<I> Default for SegmentIndex<I> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I> SegmentIndex<I> {
    /// Create an empty index.
    #[must_use]
    pub fn new() -> Self {
        Self {
            segments: Vec::new(),
        }
    }
}

impl<I: Clone> SegmentIndex<I> {
    /// Append the next segment. The first segment may start at any
    /// sequence; each later one must start at the previous segment's
    /// last sequence plus one.
    ///
    /// # Errors
    /// Returns [`SegmentError::EmptyRange`] when first exceeds last and
    /// [`SegmentError::NonContiguous`] for a gap or overlap, handing
    /// the segment back in both cases.
    pub fn append_segment(&mut self, info: SegmentInfo<I>) -> Result<(), SegmentError<I>> {
        if info.first_sequence > info.last_sequence {
            return Err(SegmentError::EmptyRange { segment: info });
        }
        if let Some(previous) = self.segments.last() {
            let expected_first = previous.last_sequence.saturating_add(1);
            if info.first_sequence != expected_first {
                return Err(SegmentError::NonContiguous {
                    segment: info,
                    expected_first,
                });
            }
        }
        self.segments.push(info);
        Ok(())
    }

    /// Return the segment containing `sequence`, if any.
    #[must_use]
    pub fn segment_for(&self, sequence: u64) -> Option<&SegmentInfo<I>> {
        let candidate = self
            .segments
            .partition_point(|segment| segment.first_sequence <= sequence)
            .checked_sub(1)?;
        self.segments
            .get(candidate)
            .filter(|segment| sequence <= segment.last_sequence)
    }

    /// Return the prefix of segments whose last sequence is below
    /// `sequence` (segments fully before it), oldest first.
    #[must_use]
    pub fn segments_before(&self, sequence: u64) -> &[SegmentInfo<I>] {
        let count = self
            .segments
            .partition_point(|segment| segment.last_sequence < sequence);
        self.segments.get(..count).unwrap_or(&[])
    }

    /// Return the saturating sum of all segment sizes.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.segments
            .iter()
            .fold(0_u64, |total, segment| total.saturating_add(segment.bytes))
    }

    /// Return how many segments the index holds.
    #[must_use]
    pub fn segment_count(&self) -> usize {
        self.segments.len()
    }

    /// Return the last covered sequence, or `None` when empty.
    #[must_use]
    pub fn last_sequence(&self) -> Option<u64> {
        self.segments.last().map(|segment| segment.last_sequence)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index() -> SegmentIndex<u32> {
        let mut index = SegmentIndex::new();
        index
            .append_segment(SegmentInfo::new(1, 1, 10, 100))
            .expect("first segment");
        index
            .append_segment(SegmentInfo::new(2, 11, 25, 150))
            .expect("second segment");
        index
            .append_segment(SegmentInfo::new(3, 26, 30, 50))
            .expect("third segment");
        index
    }

    #[test]
    fn first_segment_may_start_at_any_sequence() {
        let mut offset = SegmentIndex::new();
        offset
            .append_segment(SegmentInfo::new(9_u32, 1_000, 1_009, 10))
            .expect("offset first segment");
        assert_eq!(offset.segment_for(1_005).map(|segment| segment.id), Some(9));
        assert_eq!(offset.segment_for(999), None);
    }

    #[test]
    fn empty_range_is_rejected_with_the_segment_back() {
        let mut single: SegmentIndex<u32> = SegmentIndex::new();
        let bad = SegmentInfo::new(1, 10, 9, 5);
        assert_eq!(
            single.append_segment(bad.clone()),
            Err(SegmentError::EmptyRange { segment: bad })
        );
        assert_eq!(single.segment_count(), 0);
    }

    #[test]
    fn gaps_and_overlaps_report_the_expected_first_sequence() {
        let mut full = index();
        assert_eq!(
            full.append_segment(SegmentInfo::new(4, 32, 40, 10)),
            Err(SegmentError::NonContiguous {
                segment: SegmentInfo::new(4, 32, 40, 10),
                expected_first: 31
            })
        );
        assert!(matches!(
            full.append_segment(SegmentInfo::new(4, 30, 40, 10)),
            Err(SegmentError::NonContiguous {
                expected_first: 31,
                ..
            })
        ));
        assert_eq!(full.segment_count(), 3);
    }

    #[test]
    fn segment_for_finds_boundary_and_interior_sequences() {
        let full = index();
        assert_eq!(full.segment_for(1).map(|segment| segment.id), Some(1));
        assert_eq!(full.segment_for(10).map(|segment| segment.id), Some(1));
        assert_eq!(full.segment_for(11).map(|segment| segment.id), Some(2));
        assert_eq!(full.segment_for(30).map(|segment| segment.id), Some(3));
        assert_eq!(full.segment_for(31), None);
        assert_eq!(full.segment_for(0), None);
    }

    #[test]
    fn segments_before_returns_only_fully_earlier_segments() {
        let full = index();
        let before: Vec<u32> = full
            .segments_before(26)
            .iter()
            .map(|segment| segment.id)
            .collect();
        assert_eq!(before, [1, 2]);
        // A sequence inside segment 2 does not include segment 2.
        let inside: Vec<u32> = full
            .segments_before(20)
            .iter()
            .map(|segment| segment.id)
            .collect();
        assert_eq!(inside, [1]);
        assert_eq!(full.segments_before(1), [] as [SegmentInfo<u32>; 0]);
    }

    #[test]
    fn totals_cover_all_segments() {
        let full = index();
        assert_eq!(full.total_bytes(), 300);
        assert_eq!(full.segment_count(), 3);
        assert_eq!(full.last_sequence(), Some(30));
    }

    #[test]
    fn empty_index_answers_are_none_and_zero() {
        let empty: SegmentIndex<u32> = SegmentIndex::new();
        assert_eq!(empty.segment_for(1), None);
        assert_eq!(empty.segments_before(u64::MAX), [] as [SegmentInfo<u32>; 0]);
        assert_eq!(empty.total_bytes(), 0);
        assert_eq!(empty.last_sequence(), None);
    }
}
