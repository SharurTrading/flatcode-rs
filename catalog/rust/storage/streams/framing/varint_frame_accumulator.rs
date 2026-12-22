//! Frame incremental bytes with a canonical varint length prefix.

use crate::varint_codec::{VarintError, decode_u64_varint};
use std::error::Error;
use std::fmt;

/// The configured maximum frame size was zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ZeroMaxFrameBytes;

impl fmt::Display for ZeroMaxFrameBytes {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("max frame bytes must be positive")
    }
}

impl Error for ZeroMaxFrameBytes {}

/// A frame could not be read, and the stream cannot be resynchronized.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FrameError {
    /// A length prefix declared a frame above the configured maximum.
    FrameTooLarge {
        /// The declared frame length in bytes.
        len: u64,
        /// The configured maximum frame length in bytes.
        max: usize,
    },
    /// The length prefix is not a canonical varint that fits in `u64`.
    Corrupt(VarintError),
    /// An earlier error poisoned the stream; no further frames can be read.
    Poisoned,
}

impl fmt::Display for FrameError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FrameTooLarge { len, max } => write!(
                formatter,
                "frame length {len} exceeds the maximum of {max} bytes"
            ),
            Self::Corrupt(error) => write!(formatter, "corrupt frame length: {error}"),
            Self::Poisoned => formatter.write_str("frame stream was poisoned by an earlier error"),
        }
    }
}

impl Error for FrameError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Corrupt(error) => Some(error),
            Self::FrameTooLarge { .. } | Self::Poisoned => None,
        }
    }
}

/// Buffers chunked bytes and yields payloads framed by a varint length prefix.
///
/// Bytes arrive through [`VarintFrameAccumulator::push`] in any chunking; each
/// [`VarintFrameAccumulator::next_frame`] returns one complete payload, or `None`
/// while the prefix or payload is still incomplete. A declared length above the
/// configured maximum is rejected as soon as its prefix is complete, without
/// waiting for the payload.
///
/// There is no way to find the next frame boundary after a corrupt or oversized
/// prefix, so the first error poisons the accumulator: it returns that specific
/// error once, and [`FrameError::Poisoned`] from every later `next_frame`. Bytes
/// pushed after poisoning are retained in [`VarintFrameAccumulator::buffered_len`]
/// but never produce frames.
///
/// ```
/// use app_components::varint_frame_accumulator::VarintFrameAccumulator;
/// let mut frames = VarintFrameAccumulator::new(4)?;
/// frames.push(&[2, b'a']);
/// assert_eq!(frames.next_frame()?, None);
/// frames.push(&[b'b']);
/// assert_eq!(frames.next_frame()?, Some(b"ab".to_vec()));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct VarintFrameAccumulator {
    buffer: Vec<u8>,
    max_frame_bytes: usize,
    poisoned: bool,
}

impl VarintFrameAccumulator {
    /// Creates an accumulator accepting payloads up to `max_frame_bytes`.
    ///
    /// # Errors
    ///
    /// Returns [`ZeroMaxFrameBytes`] when `max_frame_bytes` is zero.
    pub fn new(max_frame_bytes: usize) -> Result<Self, ZeroMaxFrameBytes> {
        if max_frame_bytes == 0 {
            return Err(ZeroMaxFrameBytes);
        }
        Ok(Self {
            buffer: Vec::new(),
            max_frame_bytes,
            poisoned: false,
        })
    }

    /// Buffers more input bytes for later [`VarintFrameAccumulator::next_frame`] calls.
    pub fn push(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
    }

    /// Returns the next complete payload, or `None` if more bytes are needed.
    ///
    /// # Errors
    ///
    /// Returns [`FrameError::FrameTooLarge`] or [`FrameError::Corrupt`] for the
    /// first bad length prefix and [`FrameError::Poisoned`] ever after.
    pub fn next_frame(&mut self) -> Result<Option<Vec<u8>>, FrameError> {
        if self.poisoned {
            return Err(FrameError::Poisoned);
        }
        let (len, prefix_len) = match decode_u64_varint(&self.buffer) {
            Ok(decoded) => decoded,
            Err(VarintError::Incomplete) => return Ok(None),
            Err(error) => {
                self.poisoned = true;
                return Err(FrameError::Corrupt(error));
            }
        };
        if len > u64::try_from(self.max_frame_bytes).unwrap_or(u64::MAX) {
            self.poisoned = true;
            return Err(FrameError::FrameTooLarge {
                len,
                max: self.max_frame_bytes,
            });
        }
        let payload_len = usize::try_from(len).unwrap_or(usize::MAX);
        let Some(frame_len) = prefix_len.checked_add(payload_len) else {
            return Ok(None);
        };
        if self.buffer.len() < frame_len {
            return Ok(None);
        }
        let payload = self.buffer[prefix_len..frame_len].to_vec();
        self.buffer.drain(..frame_len);
        Ok(Some(payload))
    }

    /// Returns the number of buffered, unconsumed bytes.
    #[must_use]
    pub fn buffered_len(&self) -> usize {
        self.buffer.len()
    }

    /// Returns whether an earlier error poisoned the stream.
    #[must_use]
    pub const fn is_poisoned(&self) -> bool {
        self.poisoned
    }

    /// Returns the configured maximum payload length in bytes.
    #[must_use]
    pub const fn max_frame_bytes(&self) -> usize {
        self.max_frame_bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::varint_codec::encode_u64_varint;

    #[test]
    fn zero_max_frame_bytes_is_rejected() {
        assert!(matches!(
            VarintFrameAccumulator::new(0),
            Err(ZeroMaxFrameBytes)
        ));
        assert_eq!(
            ZeroMaxFrameBytes.to_string(),
            "max frame bytes must be positive"
        );
    }

    #[test]
    fn incomplete_prefix_and_payload_wait_for_more_bytes() {
        let mut frames = VarintFrameAccumulator::new(8).expect("valid limit");
        assert_eq!(frames.next_frame(), Ok(None));
        frames.push(&[0x80]);
        assert_eq!(frames.next_frame(), Ok(None));
        frames.push(&[0x01]);
        assert_eq!(
            frames.next_frame(),
            Err(FrameError::FrameTooLarge { len: 128, max: 8 })
        );

        let mut frames = VarintFrameAccumulator::new(8).expect("valid limit");
        frames.push(&[3, b'a', b'b']);
        assert_eq!(frames.next_frame(), Ok(None));
        assert_eq!(frames.buffered_len(), 3);
        frames.push(b"c");
        assert_eq!(frames.next_frame(), Ok(Some(b"abc".to_vec())));
        assert_eq!(frames.buffered_len(), 0);
    }

    #[test]
    fn frames_arrive_in_order_across_chunk_boundaries() {
        let mut stream = framed(b"one");
        stream.extend_from_slice(&framed(b""));
        stream.extend_from_slice(&framed(b"two"));
        let mut frames = VarintFrameAccumulator::new(8).expect("valid limit");
        let mut decoded = Vec::new();
        for chunk in stream.chunks(2) {
            frames.push(chunk);
            while let Some(frame) = frames.next_frame().expect("frame parses") {
                decoded.push(frame);
            }
        }
        assert_eq!(decoded, [b"one".to_vec(), Vec::new(), b"two".to_vec()]);
        assert_eq!(frames.next_frame(), Ok(None));
    }

    #[test]
    fn frame_at_the_maximum_is_accepted() {
        let mut frames = VarintFrameAccumulator::new(3).expect("valid limit");
        frames.push(&framed(b"abc"));
        assert_eq!(frames.next_frame(), Ok(Some(b"abc".to_vec())));
        assert!(!frames.is_poisoned());
    }

    #[test]
    fn oversized_frame_fails_once_then_the_stream_is_poisoned() {
        let mut frames = VarintFrameAccumulator::new(3).expect("valid limit");
        frames.push(&[4]);
        assert_eq!(
            frames.next_frame(),
            Err(FrameError::FrameTooLarge { len: 4, max: 3 })
        );
        assert!(frames.is_poisoned());
        frames.push(b"abcd");
        assert_eq!(frames.next_frame(), Err(FrameError::Poisoned));
        assert_eq!(frames.next_frame(), Err(FrameError::Poisoned));
    }

    #[test]
    fn non_canonical_prefix_is_corrupt_then_poisoned() {
        let mut frames = VarintFrameAccumulator::new(8).expect("valid limit");
        frames.push(&[0x80, 0x00]);
        assert_eq!(
            frames.next_frame(),
            Err(FrameError::Corrupt(VarintError::NonCanonical))
        );
        assert_eq!(frames.next_frame(), Err(FrameError::Poisoned));
    }

    #[test]
    fn overflowing_prefix_reports_its_varint_error_and_source() {
        let mut frames = VarintFrameAccumulator::new(8).expect("valid limit");
        frames.push(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x02]);
        let error = frames.next_frame().expect_err("overflowing prefix");
        assert_eq!(error, FrameError::Corrupt(VarintError::Overflow));
        assert_eq!(
            error.to_string(),
            "corrupt frame length: varint overflows u64"
        );
        assert_eq!(
            error.source().map(ToString::to_string),
            Some("varint overflows u64".to_owned())
        );
        assert_eq!(
            FrameError::Poisoned.to_string(),
            "frame stream was poisoned by an earlier error"
        );
    }

    fn framed(payload: &[u8]) -> Vec<u8> {
        let mut bytes = Vec::new();
        encode_u64_varint(
            u64::try_from(payload.len()).expect("test payload fits u64"),
            &mut bytes,
        );
        bytes.extend_from_slice(payload);
        bytes
    }
}
