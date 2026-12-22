//! Iterate length-prefixed frames from a reader until clean end or the first error.

use crate::read_length_prefixed_frame::{FrameReadError, read_length_prefixed_frame};
use std::io::Read;
use std::iter::FusedIterator;

/// An iterator over the little-endian `u32` length-prefixed frames of a reader.
///
/// Each complete frame yields `Some(Ok(payload))`, including empty payloads. A
/// clean end exactly at a frame boundary ends the iterator permanently. The
/// first read failure (a truncated header or payload, an over-limit length or an
/// I/O error reported through [`FrameReadError`]) yields `Some(Err(..))` once and
/// ends the iterator: frames cannot be resynchronized after such a failure, so
/// the iterator is fused.
///
/// ```
/// use app_components::frame_iterator::LengthPrefixedFrames;
/// let input: &[u8] = &[2, 0, 0, 0, b'a', b'b', 0, 0, 0, 0];
/// let frames: Vec<Vec<u8>> = LengthPrefixedFrames::new(input, 8)
///     .collect::<Result<_, _>>()
///     .expect("well-formed frames");
/// assert_eq!(frames, [b"ab".to_vec(), Vec::new()]);
/// ```
#[derive(Debug)]
pub struct LengthPrefixedFrames<R> {
    reader: R,
    max_payload: usize,
    done: bool,
}

impl<R> LengthPrefixedFrames<R> {
    /// Creates a frame iterator rejecting payloads above `max_payload` bytes.
    #[must_use]
    pub const fn new(reader: R, max_payload: usize) -> Self {
        Self {
            reader,
            max_payload,
            done: false,
        }
    }

    /// Returns the configured maximum payload length in bytes.
    #[must_use]
    pub const fn max_payload(&self) -> usize {
        self.max_payload
    }

    /// Returns whether the iterator has ended (clean end or an error was yielded).
    #[must_use]
    pub const fn is_done(&self) -> bool {
        self.done
    }

    /// Borrows the wrapped reader.
    #[must_use]
    pub const fn get_ref(&self) -> &R {
        &self.reader
    }

    /// Consumes this iterator and returns the wrapped reader at its current position.
    #[must_use]
    pub fn into_inner(self) -> R {
        self.reader
    }
}

impl<R: Read> Iterator for LengthPrefixedFrames<R> {
    type Item = Result<Vec<u8>, FrameReadError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        match read_length_prefixed_frame(&mut self.reader, self.max_payload) {
            Ok(Some(frame)) => Some(Ok(frame)),
            Ok(None) => {
                self.done = true;
                None
            }
            Err(error) => {
                self.done = true;
                Some(Err(error))
            }
        }
    }
}

impl<R: Read> FusedIterator for LengthPrefixedFrames<R> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yields_each_frame_then_ends_at_the_boundary() {
        let input: &[u8] = &[
            1, 0, 0, 0, b'a', 2, 0, 0, 0, b'b', b'c', 3, 0, 0, 0, b'd', b'e', b'f',
        ];
        let mut frames = LengthPrefixedFrames::new(input, 8);
        assert_eq!(frames.next().expect("first frame").expect("frame ok"), b"a");
        assert_eq!(
            frames.next().expect("second frame").expect("frame ok"),
            b"bc"
        );
        assert_eq!(
            frames.next().expect("third frame").expect("frame ok"),
            b"def"
        );
        assert!(frames.next().is_none());
        assert!(frames.next().is_none());
        assert!(frames.is_done());
    }

    #[test]
    fn empty_stream_yields_nothing() {
        let mut frames = LengthPrefixedFrames::new(&[][..], 8);
        assert!(frames.next().is_none());
        assert!(frames.next().is_none());
        assert!(frames.is_done());
    }

    #[test]
    fn truncated_frame_yields_one_error_then_fuses() {
        let mut frames = LengthPrefixedFrames::new(&[3, 0, 0, 0, 9, 8][..], 8);
        let error = frames
            .next()
            .expect("one error item")
            .expect_err("truncated payload");
        match error {
            FrameReadError::Payload {
                declared,
                prefix,
                cause,
            } => {
                assert_eq!(declared, 3);
                assert_eq!(prefix, [9, 8]);
                assert_eq!(cause.kind(), std::io::ErrorKind::UnexpectedEof);
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert!(frames.next().is_none());
        assert!(frames.next().is_none());
    }

    #[test]
    fn empty_payload_frame_is_some_ok_not_the_end() {
        let mut frames = LengthPrefixedFrames::new(&[0, 0, 0, 0][..], 0);
        assert_eq!(
            frames.next().expect("empty frame item").expect("frame ok"),
            Vec::<u8>::new()
        );
        assert!(!frames.is_done());
        assert!(frames.next().is_none());
    }

    #[test]
    fn over_limit_length_yields_one_error_then_fuses() {
        let mut frames = LengthPrefixedFrames::new(&[9, 0, 0, 0, 1][..], 4);
        let error = frames
            .next()
            .expect("one error item")
            .expect_err("length above limit");
        assert!(matches!(
            error,
            FrameReadError::Limit {
                declared: 9,
                maximum: 4
            }
        ));
        assert!(frames.next().is_none());
    }

    #[test]
    fn collect_stops_at_the_first_error_without_extra_items() {
        let input: &[u8] = &[1, 0, 0, 0, b'a', 2, 0];
        let collected: Vec<Result<Vec<u8>, FrameReadError>> =
            LengthPrefixedFrames::new(input, 8).collect();
        assert_eq!(collected.len(), 2);
        assert_eq!(collected[0].as_ref().expect("first frame ok"), b"a");
        assert!(matches!(collected[1], Err(FrameReadError::Header { .. })));
    }

    #[test]
    fn into_inner_recovers_the_reader_after_partial_consumption() {
        let input: &[u8] = &[1, 0, 0, 0, b'a', 7, 7];
        let mut frames = LengthPrefixedFrames::new(input, 8);
        assert_eq!(frames.max_payload(), 8);
        assert_eq!(frames.next().expect("frame item").expect("frame ok"), b"a");
        assert_eq!(frames.get_ref(), &[7, 7].as_slice());
        assert_eq!(frames.into_inner(), &[7, 7][..]);
    }
}
