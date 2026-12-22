//! Write disjoint byte slices via vectored I/O while tracking the exact acknowledged prefix.
//!
//! ```rust
//! use app_components::write_all_vectored_counted::write_all_vectored_counted;
//! let mut output = Vec::new();
//! let written = write_all_vectored_counted(&mut output, &[b"HDR:", b"payload"]);
//! assert!(matches!(written, Ok(11)));
//! assert_eq!(output, b"HDR:payload");
//! ```

use crate::write_all_counted::WriteFailure;
use std::io::{self, IoSlice, Write};

fn collect_nonempty<'a>(slices: &[&'a [u8]]) -> Result<(Vec<IoSlice<'a>>, usize), WriteFailure> {
    let mut total = 0_usize;
    let mut buffers = Vec::new();
    // Windows stores the length of each I/O slice in a 32-bit field.
    for slice in slices
        .iter()
        .flat_map(|bytes| bytes.chunks(u32::MAX as usize))
    {
        total = total.checked_add(slice.len()).ok_or_else(|| WriteFailure {
            written: 0,
            cause: io::ErrorKind::InvalidData.into(),
        })?;
        buffers.try_reserve(1).map_err(|_| WriteFailure {
            written: 0,
            cause: io::ErrorKind::OutOfMemory.into(),
        })?;
        buffers.push(IoSlice::new(slice));
    }
    Ok((buffers, total))
}

/// Write every byte across `slices` in order using `Write::write_vectored`.
///
/// Empty slices are skipped. Returns the total number of bytes written on success.
///
/// # Errors
/// Returns the exact successfully written prefix length and the cause when a write
/// fails, returns zero on nonempty remaining data, overflows `usize`, fails to
/// allocate the slice table, or reports more bytes than remain.
/// `ErrorKind::Interrupted` is retried without losing progress.
pub fn write_all_vectored_counted(
    writer: &mut impl Write,
    slices: &[&[u8]],
) -> Result<usize, WriteFailure> {
    let (mut buffers, mut remaining) = collect_nonempty(slices)?;
    let mut pending = buffers.as_mut_slice();
    let mut written = 0_usize;
    while remaining > 0 {
        match writer.write_vectored(pending) {
            Ok(0) => {
                return Err(WriteFailure {
                    written,
                    cause: io::ErrorKind::WriteZero.into(),
                });
            }
            Ok(count) if count <= remaining => {
                IoSlice::advance_slices(&mut pending, count);
                written = written.saturating_add(count);
                remaining = remaining.saturating_sub(count);
            }
            Ok(_) => {
                return Err(WriteFailure {
                    written,
                    cause: io::ErrorKind::InvalidData.into(),
                });
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(cause) => return Err(WriteFailure { written, cause }),
        }
    }
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::VecDeque;

    #[test]
    fn empty_inputs_succeed_without_calling_writer() {
        let mut writer = VectoredWriter::new([]);
        assert_eq!(write_all_vectored_counted(&mut writer, &[]).unwrap(), 0);
        assert_eq!(
            write_all_vectored_counted(&mut writer, &[b"", b""]).unwrap(),
            0
        );
        assert_eq!(writer.calls, 0);
    }

    #[test]
    fn skips_empty_slices_and_splits_short_writes_across_boundaries() {
        let mut writer = VectoredWriter::new([
            Step::Accept(3),
            Step::Error(io::ErrorKind::Interrupted),
            Step::Accept(4),
            Step::Accept(2),
            Step::Accept(10),
        ]);
        let slices: &[&[u8]] = &[b"", b"ab", b"", b"cdef", b"", b"ghij", b""];
        let written = write_all_vectored_counted(&mut writer, slices).expect("complete");
        assert_eq!(written, 10);
        assert_eq!(writer.output, b"abcdefghij");
        assert!(!writer.saw_empty_slice);
    }

    #[test]
    fn reports_exact_written_prefix_across_partial_slice_failure() {
        let mut writer =
            VectoredWriter::new([Step::Accept(3), Step::Error(io::ErrorKind::WouldBlock)]);
        let slices: &[&[u8]] = &[b"header", b"body"];
        let err = write_all_vectored_counted(&mut writer, slices).expect_err("would block");
        assert_eq!(err.written, 3);
        assert_eq!(err.cause.kind(), io::ErrorKind::WouldBlock);
        assert_eq!(writer.output, b"hea");
        assert!(writer.max_bufs_seen > 1);

        let mut later =
            VectoredWriter::new([Step::Accept(5), Step::Error(io::ErrorKind::BrokenPipe)]);
        let slices: &[&[u8]] = &[b"", b"ab", b"", b"cdef", b"gh"];
        let err = write_all_vectored_counted(&mut later, slices).expect_err("broken pipe");
        assert_eq!(err.written, 5);
        assert_eq!(later.output, b"abcde");
        assert!(!later.saw_empty_slice);
        assert!(later.max_bufs_seen > 1);
    }

    #[test]
    fn treats_zero_write_as_failure_with_prior_progress() {
        let mut writer = VectoredWriter::new([Step::Accept(2), Step::Accept(0)]);
        let err = write_all_vectored_counted(&mut writer, &[b"ab", b"cd"]).expect_err("write zero");
        assert_eq!(err.written, 2);
        assert_eq!(err.cause.kind(), io::ErrorKind::WriteZero);
        assert_eq!(writer.output, b"ab");
    }

    #[test]
    fn rejects_writer_reporting_more_bytes_than_remaining() {
        let err =
            write_all_vectored_counted(&mut OverreportingWriter, &[b"ab", b"cd"]).unwrap_err();
        assert_eq!(err.written, 0);
        assert_eq!(err.cause.kind(), io::ErrorKind::InvalidData);

        let mut partial_over = VectoredWriter::new([Step::Accept(2), Step::Overreport]);
        let err = write_all_vectored_counted(&mut partial_over, &[b"ab", b"cd"]).unwrap_err();
        assert_eq!(err.written, 2);
        assert_eq!(err.cause.kind(), io::ErrorKind::InvalidData);
        assert_eq!(partial_over.output, b"ab");
    }

    #[test]
    fn matches_concatenated_bytes_for_all_single_split_chunk_sizes() {
        let slices: &[&[u8]] = &[b"a", b"", b"bc", b"def", b"", b"g"];
        let expected: Vec<u8> = slices.iter().copied().flatten().copied().collect();
        for step in 1..=expected.len() {
            let steps: VecDeque<_> = std::iter::repeat_with(|| Step::Accept(step))
                .take(expected.len().div_ceil(step))
                .collect();
            let mut writer = VectoredWriter::new(steps);
            let written = write_all_vectored_counted(&mut writer, slices).expect("complete");
            assert_eq!(written, expected.len());
            assert_eq!(writer.output, expected);
        }
    }

    enum Step {
        Accept(usize),
        Error(io::ErrorKind),
        Overreport,
    }

    struct VectoredWriter {
        steps: VecDeque<Step>,
        output: Vec<u8>,
        calls: usize,
        saw_empty_slice: bool,
        max_bufs_seen: usize,
    }

    impl VectoredWriter {
        fn new(steps: impl Into<VecDeque<Step>>) -> Self {
            Self {
                steps: steps.into(),
                output: Vec::new(),
                calls: 0,
                saw_empty_slice: false,
                max_bufs_seen: 0,
            }
        }
    }

    impl Write for VectoredWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.write_vectored(&[IoSlice::new(buf)])
        }

        fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
            self.calls = self.calls.saturating_add(1);
            self.max_bufs_seen = self.max_bufs_seen.max(bufs.len());
            if bufs.iter().any(|b| b.is_empty()) {
                self.saw_empty_slice = true;
            }
            match self.steps.pop_front() {
                Some(Step::Accept(limit)) => {
                    let mut left = limit;
                    let mut copied = 0_usize;
                    for buf in bufs {
                        if left == 0 {
                            break;
                        }
                        let take = buf.len().min(left);
                        self.output.extend_from_slice(&buf[..take]);
                        copied = copied.saturating_add(take);
                        left = left.saturating_sub(take);
                    }
                    Ok(copied)
                }
                Some(Step::Error(kind)) => Err(kind.into()),
                Some(Step::Overreport) => Ok(bufs
                    .iter()
                    .map(|b| b.len())
                    .sum::<usize>()
                    .saturating_add(1)),
                None => Err(io::Error::other("unexpected write call")),
            }
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct OverreportingWriter;

    impl Write for OverreportingWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            Ok(buf.len().saturating_add(1))
        }

        fn write_vectored(&mut self, bufs: &[IoSlice<'_>]) -> io::Result<usize> {
            Ok(bufs
                .iter()
                .map(|b| b.len())
                .sum::<usize>()
                .saturating_add(1))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}
