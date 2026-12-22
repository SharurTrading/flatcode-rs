//! Import length-prefixed records from a reader into a sink in bounded batches.

use crate::commit_batcher::{BatcherConfigError, CommitBatcher};
use crate::counting_reader::CountingReader;
use crate::frame_iterator::LengthPrefixedFrames;
pub use crate::read_length_prefixed_frame::FrameReadError;
use std::error::Error;
use std::fmt;
use std::io::{self, Read};

/// What a completed import consumed and committed.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ImportReport {
    /// Records handed to the sink in batches it accepted.
    pub records: u64,
    /// Batches the sink accepted.
    pub batches: u64,
    /// Bytes read from the source, including frame headers.
    pub bytes_read: u64,
}

/// A failed import. Batches the sink accepted stay accepted in every case.
#[derive(Debug)]
pub enum ImportError {
    /// A frame could not be read; records still pending in the open batch
    /// were not handed to the sink.
    Frame(FrameReadError),
    /// The sink rejected a batch.
    Sink {
        /// The sink's error.
        source: io::Error,
        /// Records committed in earlier accepted batches.
        records_committed: u64,
    },
    /// The batch limits were invalid; nothing was read.
    Batcher(BatcherConfigError),
}

impl fmt::Display for ImportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Frame(error) => write!(formatter, "frame read failed: {error:?}"),
            Self::Sink {
                source,
                records_committed,
            } => write!(
                formatter,
                "sink failed after {records_committed} committed records: {source}"
            ),
            Self::Batcher(error) => write!(formatter, "invalid batch limits: {error}"),
        }
    }
}

impl Error for ImportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Frame(_) => None,
            Self::Sink { source, .. } => Some(source),
            Self::Batcher(error) => Some(error),
        }
    }
}

impl From<FrameReadError> for ImportError {
    fn from(error: FrameReadError) -> Self {
        Self::Frame(error)
    }
}

impl From<BatcherConfigError> for ImportError {
    fn from(error: BatcherConfigError) -> Self {
        Self::Batcher(error)
    }
}

/// Reads frames from `reader` and hands their payloads to `sink` in batches.
///
/// Frames use the little-endian `u32` length-prefixed format and payloads
/// above `max_payload` bytes are rejected. A batch flushes to the sink when
/// it reaches `max_records` records or `max_batch_bytes` total payload bytes;
/// a record larger than the byte limit therefore flushes alone. The final
/// partial batch flushes at a clean end of input, and an empty stream calls
/// the sink zero times.
///
/// Any error aborts the import with no report: batches the sink already
/// accepted stay committed, and a sink failure reports how many records that
/// covers. Records read into the still-open batch when a frame error occurs
/// are dropped without reaching the sink.
///
/// ```
/// use app_components::import_pipeline::import_framed_records;
/// let input: &[u8] = &[2, 0, 0, 0, b'a', b'b', 1, 0, 0, 0, b'c'];
/// let mut batches = Vec::new();
/// let report = import_framed_records(input, 8, 10, 64, &mut |batch| {
///     batches.push(batch);
///     Ok(())
/// })?;
/// assert_eq!(report.records, 2);
/// assert_eq!(batches, [[b"ab".to_vec(), b"c".to_vec()]]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Errors
///
/// Returns [`ImportError::Batcher`] for zero batch limits before reading,
/// [`ImportError::Frame`] for the first unreadable frame, and
/// [`ImportError::Sink`] when the sink rejects a batch.
pub fn import_framed_records<R: Read>(
    reader: R,
    max_payload: usize,
    max_records: usize,
    max_batch_bytes: usize,
    sink: &mut impl FnMut(Vec<Vec<u8>>) -> io::Result<()>,
) -> Result<ImportReport, ImportError> {
    let mut batcher = CommitBatcher::new(max_records, max_batch_bytes)?;
    let mut frames = LengthPrefixedFrames::new(CountingReader::new(reader), max_payload);
    let mut report = ImportReport::default();
    for frame in &mut frames {
        let payload = frame?;
        let payload_bytes = payload.len();
        if let Some(batch) = batcher.push(payload, payload_bytes) {
            commit_batch(batch, sink, &mut report)?;
        }
    }
    let tail = batcher.flush();
    if !tail.is_empty() {
        commit_batch(tail, sink, &mut report)?;
    }
    report.bytes_read = frames.into_inner().bytes_read();
    Ok(report)
}

/// Hands one batch to the sink and credits the report only on acceptance.
fn commit_batch(
    batch: Vec<Vec<u8>>,
    sink: &mut impl FnMut(Vec<Vec<u8>>) -> io::Result<()>,
    report: &mut ImportReport,
) -> Result<(), ImportError> {
    let batch_records = u64::try_from(batch.len()).unwrap_or(u64::MAX);
    sink(batch).map_err(|source| ImportError::Sink {
        source,
        records_committed: report.records,
    })?;
    report.records = report.records.saturating_add(batch_records);
    report.batches = report.batches.saturating_add(1);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn imports_all_frames_as_one_final_partial_batch() {
        let input = framed(&[b"a", b"bb", b""]);
        let mut batches = Vec::new();
        let report = import_framed_records(&input[..], 8, 10, 64, &mut |batch| {
            batches.push(batch);
            Ok(())
        })
        .expect("import well-formed frames");
        assert_eq!(batches, [[b"a".to_vec(), b"bb".to_vec(), Vec::new()]]);
        assert_eq!(
            report,
            ImportReport {
                records: 3,
                batches: 1,
                bytes_read: u64::try_from(input.len()).expect("small input"),
            }
        );
    }

    #[test]
    fn record_limit_splits_batches_and_byte_limit_flushes_early() {
        let input = framed(&[b"aa", b"bb", b"cc", b"dd"]);
        let mut batches = Vec::new();
        let report = import_framed_records(&input[..], 8, 3, 64, &mut |batch| {
            batches.push(batch);
            Ok(())
        })
        .expect("import by record limit");
        assert_eq!(batches.len(), 2);
        assert_eq!(batches[0].len(), 3);
        assert_eq!(batches[1], [b"dd".to_vec()]);
        assert_eq!(report.batches, 2);
        assert_eq!(report.records, 4);

        let mut batches = Vec::new();
        import_framed_records(&input[..], 8, 10, 4, &mut |batch| {
            batches.push(batch);
            Ok(())
        })
        .expect("import by byte limit");
        assert_eq!(
            batches,
            [
                [b"aa".to_vec(), b"bb".to_vec()],
                [b"cc".to_vec(), b"dd".to_vec()]
            ]
        );
    }

    #[test]
    fn empty_stream_commits_nothing_and_calls_no_sink() {
        let mut calls = 0_usize;
        let report = import_framed_records(&[][..], 8, 10, 64, &mut |_| {
            calls = calls.saturating_add(1);
            Ok(())
        })
        .expect("import empty stream");
        assert_eq!(calls, 0);
        assert_eq!(report, ImportReport::default());
    }

    #[test]
    fn zero_batch_limits_fail_before_reading_anything() {
        let input = framed(&[b"a"]);
        let mut calls = 0_usize;
        let zero_records = import_framed_records(&input[..], 8, 0, 64, &mut |_| {
            calls = calls.saturating_add(1);
            Ok(())
        });
        assert!(matches!(
            zero_records,
            Err(ImportError::Batcher(BatcherConfigError::ZeroMaxRecords))
        ));
        let zero_bytes = import_framed_records(&input[..], 8, 10, 0, &mut |_| Ok(()));
        assert!(matches!(
            zero_bytes,
            Err(ImportError::Batcher(BatcherConfigError::ZeroMaxBytes))
        ));
        assert_eq!(calls, 0);
    }

    #[test]
    fn frame_error_aborts_with_the_open_batch_dropped() {
        let mut input = framed(&[b"a", b"bb"]);
        input.extend_from_slice(&[9, 0, 0, 0, b'x']);
        let mut batches = Vec::new();
        let error = import_framed_records(&input[..], 8, 10, 64, &mut |batch| {
            batches.push(batch);
            Ok(())
        })
        .expect_err("over-limit frame");
        assert!(matches!(
            error,
            ImportError::Frame(FrameReadError::Limit {
                declared: 9,
                maximum: 8
            })
        ));
        assert_eq!(batches, Vec::<Vec<Vec<u8>>>::new());
        assert!(error.to_string().contains("frame read failed"));
    }

    #[test]
    fn sink_error_reports_records_committed_in_earlier_batches() {
        let input = framed(&[b"a", b"b", b"c"]);
        let mut calls = 0_usize;
        let error = import_framed_records(&input[..], 8, 2, 64, &mut |_| {
            calls = calls.saturating_add(1);
            if calls == 1 {
                Ok(())
            } else {
                Err(io::Error::new(io::ErrorKind::StorageFull, "sink full"))
            }
        })
        .expect_err("second batch rejected");
        match error {
            ImportError::Sink {
                source,
                records_committed,
            } => {
                assert_eq!(source.kind(), io::ErrorKind::StorageFull);
                assert_eq!(records_committed, 2);
            }
            other => panic!("unexpected error: {other:?}"),
        }
        assert_eq!(calls, 2);
    }

    fn framed(payloads: &[&[u8]]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for payload in payloads {
            let len = u32::try_from(payload.len()).expect("test payload fits u32");
            bytes.extend_from_slice(&len.to_le_bytes());
            bytes.extend_from_slice(payload);
        }
        bytes
    }
}
