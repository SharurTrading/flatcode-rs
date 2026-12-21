//! Frame incremental binary data with a little-endian 32-bit payload length.

/// Invalid frame length.
#[derive(Debug, PartialEq, Eq)]
pub enum FrameError {
    /// A frame's declared payload exceeds the configured limit or host size.
    Length,
}

/// Parser state for the next frame.
#[derive(Clone, Copy)]
enum State {
    Header { bytes: [u8; 4], filled: usize },
    Payload { remaining: usize },
}

/// Incremental length-prefix framer.
pub struct LengthFrameAccumulator {
    max_payload: usize,
    state: State,
    pending: Vec<u8>,
}

impl LengthFrameAccumulator {
    /// Create a framer for the supplied maximum payload length.
    #[must_use]
    pub fn new(max_payload: usize) -> Self {
        Self {
            max_payload,
            state: State::Header {
                bytes: [0; 4],
                filled: 0,
            },
            pending: Vec::new(),
        }
    }

    /// Return whether all received data ends exactly at a frame boundary.
    #[must_use]
    pub fn is_between_frames(&self) -> bool {
        matches!(self.state, State::Header { filled: 0, .. })
    }

    /// Read complete frames from the chunk and retain a final partial frame.
    ///
    /// # Errors
    /// A declared length above the configured ceiling rejects the entire chunk.
    pub fn push(&mut self, chunk: &[u8]) -> Result<Vec<Vec<u8>>, FrameError> {
        // Validate headers and identify payload slices without copying any prior partial frame.
        let mut state = self.state;
        let mut parts = Vec::new();
        let mut remaining = chunk;
        while !remaining.is_empty() {
            match state {
                State::Header { mut bytes, filled } => {
                    let needed = bytes.len().checked_sub(filled).ok_or(FrameError::Length)?;
                    let (part, rest) = remaining.split_at(needed.min(remaining.len()));
                    let filled_end = filled.checked_add(part.len()).ok_or(FrameError::Length)?;
                    bytes[filled..filled_end].copy_from_slice(part);
                    remaining = rest;
                    if filled_end == bytes.len() {
                        let length = usize::try_from(u32::from_le_bytes(bytes))
                            .map_err(|_| FrameError::Length)?;
                        if length > self.max_payload {
                            return Err(FrameError::Length);
                        }
                        if length == 0 {
                            parts.push((&[][..], true));
                            state = State::Header {
                                bytes: [0; 4],
                                filled: 0,
                            };
                        } else {
                            state = State::Payload { remaining: length };
                        }
                    } else {
                        state = State::Header {
                            bytes,
                            filled: filled_end,
                        };
                    }
                }
                State::Payload { remaining: needed } => {
                    let (part, rest) = remaining.split_at(needed.min(remaining.len()));
                    let needed = needed.checked_sub(part.len()).ok_or(FrameError::Length)?;
                    remaining = rest;
                    parts.push((part, needed == 0));
                    state = if needed == 0 {
                        State::Header {
                            bytes: [0; 4],
                            filled: 0,
                        }
                    } else {
                        State::Payload { remaining: needed }
                    };
                }
            }
        }

        let mut output = Vec::new();
        for (part, complete) in parts {
            self.pending.extend_from_slice(part);
            if complete {
                output.push(std::mem::take(&mut self.pending));
            }
        }
        self.state = state;
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_split_header_and_payload() {
        let mut framer = LengthFrameAccumulator::new(3);
        assert_eq!(framer.push(&[2, 0]), Ok(vec![]));
        assert!(!framer.is_between_frames());
        assert_eq!(framer.push(&[0, 0, 9]), Ok(vec![]));
        assert_eq!(framer.push(&[8, 0, 0, 0, 0]), Ok(vec![vec![9, 8], vec![]]));
        assert!(framer.is_between_frames());
    }

    #[test]
    fn all_two_chunk_partitions_preserve_frame_sequence() {
        let bytes = [2, 0, 0, 0, 9, 8, 0, 0, 0, 0, 1, 0, 0, 0, 7];
        for split in 0..=bytes.len() {
            let (left, right) = bytes.split_at(split);
            let mut framer = LengthFrameAccumulator::new(2);
            let mut decoded = framer.push(left).expect("first chunk");
            decoded.extend(framer.push(right).expect("second chunk"));
            assert_eq!(decoded, [vec![9, 8], vec![], vec![7]]);
            assert!(framer.is_between_frames());
        }
    }

    #[test]
    fn rejected_chunk_keeps_partial_header() {
        let mut framer = LengthFrameAccumulator::new(2);
        assert_eq!(framer.push(&[1, 0]), Ok(vec![]));
        assert_eq!(framer.push(&[2, 0]), Err(FrameError::Length));
        assert!(!framer.is_between_frames());
        assert_eq!(framer.push(&[0, 0, 7]), Ok(vec![vec![7]]));
        assert!(framer.is_between_frames());
    }

    #[test]
    fn rejected_chunk_keeps_previous_partial_frame() {
        let mut framer = LengthFrameAccumulator::new(2);
        assert_eq!(framer.push(&[1, 0, 0, 0]), Ok(vec![]));
        assert_eq!(framer.push(&[9, 3, 0, 0, 0]), Err(FrameError::Length));
        assert!(!framer.is_between_frames());
        assert_eq!(framer.push(&[7]), Ok(vec![vec![7]]));
    }
}
