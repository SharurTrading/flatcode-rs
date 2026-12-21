//! Frame incremental bytes by a nonempty multi-byte delimiter, including delimiters spanning chunk boundaries.

/// A frame exceeded the payload ceiling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DelimiterLimit;

/// Incremental delimiter framer.
pub struct DelimiterAccumulator {
    delimiter: Vec<u8>,
    prefix: Vec<usize>,
    payload: Vec<u8>,
    matched: usize,
    max_payload: usize,
}

impl DelimiterAccumulator {
    /// Create an empty framer; an empty delimiter is invalid.
    #[must_use]
    pub fn new(delimiter: &[u8], max_payload: usize) -> Option<Self> {
        if delimiter.is_empty() {
            return None;
        }
        Some(Self {
            delimiter: delimiter.to_vec(),
            prefix: crate::prefix_function::prefix_function(delimiter),
            payload: Vec::new(),
            matched: 0,
            max_payload,
        })
    }

    /// Accept a chunk and return newly completed payloads.
    ///
    /// # Errors
    /// Any frame exceeding the payload ceiling rejects the entire chunk.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Vec<u8>>, DelimiterLimit> {
        // Preflight against counters so a chunk cannot partially commit or copy earlier payloads.
        let mut length = self.payload.len();
        let mut matched = self.matched;
        let mut record_ends = Vec::new();
        for (index, &byte) in chunk.iter().enumerate() {
            while matched != 0 && self.delimiter[matched] != byte {
                matched = self.prefix[matched.saturating_sub(1)];
            }
            if self.delimiter[matched] == byte {
                matched = matched.checked_add(1).ok_or(DelimiterLimit)?;
            }
            length = length.checked_add(1).ok_or(DelimiterLimit)?;
            if length.checked_sub(matched).ok_or(DelimiterLimit)? > self.max_payload {
                return Err(DelimiterLimit);
            }
            if matched == self.delimiter.len() {
                record_ends.push(index.checked_add(1).ok_or(DelimiterLimit)?);
                length = 0;
                matched = 0;
            }
        }

        let mut records = Vec::with_capacity(record_ends.len());
        let mut start = 0;
        for end in record_ends {
            self.payload.extend_from_slice(&chunk[start..end]);
            self.payload
                .truncate(self.payload.len().saturating_sub(self.delimiter.len()));
            records.push(std::mem::take(&mut self.payload));
            start = end;
        }
        self.payload.extend_from_slice(&chunk[start..]);
        self.matched = matched;
        Ok(records)
    }

    /// Return any remaining unterminated bytes if they fit the payload ceiling.
    ///
    /// # Errors
    /// A partial delimiter may make the final unterminated payload exceed the ceiling.
    pub fn finish(&mut self) -> Result<Option<Vec<u8>>, DelimiterLimit> {
        if self.payload.len() > self.max_payload {
            return Err(DelimiterLimit);
        }
        self.matched = 0;
        Ok((!self.payload.is_empty()).then(|| std::mem::take(&mut self.payload)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_delimiters_split_across_chunks() {
        let mut framer = DelimiterAccumulator::new(b"END", 10).expect("nonempty");
        assert_eq!(framer.push(b"abcE"), Ok(vec![]));
        assert_eq!(framer.push(b"NDENDtail"), Ok(vec![b"abc".to_vec(), vec![]]));
        assert_eq!(framer.finish(), Ok(Some(b"tail".to_vec())));
    }

    #[test]
    fn supports_self_overlapping_delimiter_prefix() {
        let mut framer = DelimiterAccumulator::new(b"abab", 10).expect("nonempty");
        assert_eq!(framer.push(b"aba"), Ok(vec![]));
        assert_eq!(framer.push(b"aabab"), Ok(vec![b"abaa".to_vec()]));
    }

    #[test]
    fn rejects_oversized_payload_atomically() {
        let mut framer = DelimiterAccumulator::new(b"||", 3).expect("nonempty");
        assert_eq!(framer.push(b"ab"), Ok(vec![]));
        assert_eq!(framer.push(b"cd"), Err(DelimiterLimit));
        assert_eq!(framer.push(b"c||"), Ok(vec![b"abc".to_vec()]));
    }

    #[test]
    fn every_split_preserves_frames_with_overlapping_delimiter_prefix() {
        let input = b"abaaababababtail";
        for split in 0..=input.len() {
            let (left, right) = input.split_at(split);
            let mut framer = DelimiterAccumulator::new(b"abab", 4).expect("nonempty");
            let mut records = framer.push(left).expect("first chunk");
            records.extend(framer.push(right).expect("second chunk"));
            assert_eq!(records, [b"abaa".to_vec(), Vec::new()]);
            assert_eq!(framer.finish(), Ok(Some(b"tail".to_vec())));
        }
    }

    #[test]
    fn rejects_entire_chunk_even_after_valid_frame() {
        let mut framer = DelimiterAccumulator::new(b"||", 3).expect("nonempty");
        assert_eq!(framer.push(b"ab"), Ok(vec![]));
        assert_eq!(framer.push(b"||toolong"), Err(DelimiterLimit));
        assert_eq!(framer.push(b"c||"), Ok(vec![b"abc".to_vec()]));
    }

    #[test]
    fn reports_final_partial_delimiter_exceeding_payload_budget() {
        let mut framer = DelimiterAccumulator::new(b"||", 1).expect("nonempty");
        assert_eq!(framer.push(b"a|"), Ok(vec![]));
        assert_eq!(framer.finish(), Err(DelimiterLimit));
        assert_eq!(framer.push(b"|"), Ok(vec![b"a".to_vec()]));
    }
}
