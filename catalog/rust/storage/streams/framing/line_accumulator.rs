//! Frame arbitrarily chunked bytes into LF-terminated lines with bounded retained state.

/// Offset in the input chunk at which the active line crossed its limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineLimit {
    /// Zero-based chunk offset.
    pub offset: usize,
}

/// Incremental binary-safe LF framer.
pub struct LineAccumulator {
    max_line: usize,
    pending: Vec<u8>,
}

impl LineAccumulator {
    /// Create an empty framer with a maximum line length excluding LF.
    #[must_use]
    pub fn new(max_line: usize) -> Self {
        Self {
            max_line,
            pending: Vec::new(),
        }
    }

    /// Accept a chunk, returning every newly completed line in input order.
    ///
    /// # Errors
    /// Reports the first byte crossing the configured line length.
    /// All state remains unchanged on rejection.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Vec<u8>>, LineLimit> {
        let mut length = self.pending.len();
        for (offset, &byte) in chunk.iter().enumerate() {
            if byte == b'\n' {
                length = 0;
            } else {
                length = length.checked_add(1).ok_or(LineLimit { offset })?;
                if length > self.max_line {
                    return Err(LineLimit { offset });
                }
            }
        }
        let mut lines = Vec::new();
        for part in chunk.split_inclusive(|&byte| byte == b'\n') {
            if let Some(body) = part.strip_suffix(b"\n") {
                self.pending.extend_from_slice(body);
                lines.push(std::mem::take(&mut self.pending));
            } else {
                self.pending.extend_from_slice(part);
            }
        }
        Ok(lines)
    }

    /// Return a remaining unterminated nonempty line and reset the framer.
    pub fn finish(&mut self) -> Option<Vec<u8>> {
        (!self.pending.is_empty()).then(|| std::mem::take(&mut self.pending))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembles_lines_across_chunk_boundaries() {
        let mut accumulator = LineAccumulator::new(5);
        assert_eq!(accumulator.push(b"ab"), Ok(vec![]));
        assert_eq!(
            accumulator.push(b"c\n\nd"),
            Ok(vec![b"abc".to_vec(), Vec::new()])
        );
        assert_eq!(accumulator.finish(), Some(b"d".to_vec()));
        assert_eq!(accumulator.finish(), None);
    }

    #[test]
    fn rejects_oversized_chunk_without_mutation() {
        let mut accumulator = LineAccumulator::new(3);
        assert_eq!(accumulator.push(b"a"), Ok(vec![]));
        assert_eq!(accumulator.push(b"b\n1234"), Err(LineLimit { offset: 5 }));
        assert_eq!(accumulator.push(b"z\n"), Ok(vec![b"az".to_vec()]));
    }

    #[test]
    fn supports_empty_lines_with_zero_limit() {
        let mut accumulator = LineAccumulator::new(0);
        assert_eq!(accumulator.push(b"\n\n"), Ok(vec![vec![], vec![]]));
        assert_eq!(accumulator.push(b"x"), Err(LineLimit { offset: 0 }));
    }

    #[test]
    fn every_chunk_boundary_preserves_the_same_lines_and_tail() {
        let input = b"one\n\ntwo\r\nend";
        for split in 0..=input.len() {
            let (left, right) = input.split_at(split);
            let mut reader = LineAccumulator::new(4);
            let mut lines = reader.push(left).unwrap();
            lines.extend(reader.push(right).unwrap());
            assert_eq!(lines, [b"one".to_vec(), Vec::new(), b"two\r".to_vec()]);
            assert_eq!(reader.finish(), Some(b"end".to_vec()));
        }
    }
}
