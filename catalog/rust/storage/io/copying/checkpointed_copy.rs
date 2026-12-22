//! Copy a stream while reporting durable checkpoint totals to the caller.

use std::io::{self, Read, Write};

/// Copy all of `reader` to `writer`, checkpointing as bytes land.
///
/// After each written chunk, while the total has reached the next
/// multiple of `checkpoint_every_bytes`, the writer is flushed and
/// `on_checkpoint(total)` runs; an interval of zero disables periodic
/// checkpoints. At end of input the writer is flushed and exactly one
/// final checkpoint fires for the end total, unless a periodic
/// checkpoint already reported that same total. Empty input therefore
/// reports a single checkpoint of zero.
///
/// # Errors
/// Returns `InvalidInput` for an empty `buffer`, propagates read, write
/// and flush errors, and propagates a checkpoint callback error after
/// the bytes for that total were written and flushed. On any error, the
/// last total the callback accepted is the caller's recovery point;
/// bytes written past it may need to be discarded or replayed.
pub fn checkpointed_copy<R: Read, W: Write>(
    reader: &mut R,
    writer: &mut W,
    buffer: &mut [u8],
    checkpoint_every_bytes: u64,
    on_checkpoint: &mut impl FnMut(u64) -> io::Result<()>,
) -> io::Result<u64> {
    if buffer.is_empty() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let mut total = 0_u64;
    let mut next_checkpoint = checkpoint_every_bytes;
    let mut last_checkpointed: Option<u64> = None;
    loop {
        let count = loop {
            match reader.read(buffer) {
                Ok(count) => break count,
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(error) => return Err(error),
            }
        };
        if count == 0 {
            break;
        }
        if count > buffer.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        writer.write_all(&buffer[..count])?;
        total = total.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        if checkpoint_every_bytes > 0 {
            while total >= next_checkpoint {
                writer.flush()?;
                on_checkpoint(total)?;
                last_checkpointed = Some(total);
                match next_checkpoint.checked_add(checkpoint_every_bytes) {
                    Some(next) => next_checkpoint = next,
                    None => break,
                }
            }
        }
    }
    writer.flush()?;
    if last_checkpointed != Some(total) {
        on_checkpoint(total)?;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    struct ShortWriter {
        output: Vec<u8>,
        per_call: usize,
        flushes: usize,
    }

    impl Write for ShortWriter {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            let count = input.len().min(self.per_call);
            self.output.extend_from_slice(&input[..count]);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            self.flushes = self.flushes.saturating_add(1);
            Ok(())
        }
    }

    #[test]
    fn copies_all_bytes_and_checkpoints_as_thresholds_pass() {
        let mut reader = Cursor::new(vec![1_u8, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        let mut writer = ShortWriter {
            output: Vec::new(),
            per_call: 3,
            flushes: 0,
        };
        let mut checkpoints = Vec::new();
        let mut buffer = [0_u8; 4];
        let total = checkpointed_copy(&mut reader, &mut writer, &mut buffer, 3, &mut |total| {
            checkpoints.push(total);
            Ok(())
        })
        .expect("copy succeeds");
        assert_eq!(total, 10);
        assert_eq!(writer.output, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]);
        // Chunks land at 4, 8, 10; each passes the next multiple of 3.
        assert_eq!(checkpoints, [4, 8, 10]);
        assert!(writer.flushes >= checkpoints.len());
    }

    #[test]
    fn final_checkpoint_fires_once_when_total_lands_on_a_multiple() {
        let mut reader = Cursor::new(b"abcdef".to_vec());
        let mut writer = Vec::new();
        let mut checkpoints = Vec::new();
        let mut buffer = [0_u8; 2];
        let total = checkpointed_copy(&mut reader, &mut writer, &mut buffer, 2, &mut |total| {
            checkpoints.push(total);
            Ok(())
        })
        .expect("copy succeeds");
        assert_eq!(total, 6);
        assert_eq!(writer, b"abcdef");
        assert_eq!(checkpoints, [2, 4, 6]);
    }

    #[test]
    fn zero_interval_reports_only_the_final_checkpoint() {
        let mut reader = Cursor::new(b"hello".to_vec());
        let mut writer = Vec::new();
        let mut checkpoints = Vec::new();
        let mut buffer = [0_u8; 8];
        let total = checkpointed_copy(&mut reader, &mut writer, &mut buffer, 0, &mut |total| {
            checkpoints.push(total);
            Ok(())
        })
        .expect("copy succeeds");
        assert_eq!(total, 5);
        assert_eq!(writer, b"hello");
        assert_eq!(checkpoints, [5]);
    }

    #[test]
    fn empty_input_reports_a_single_zero_checkpoint() {
        let mut reader = Cursor::new(Vec::new());
        let mut writer = Vec::new();
        let mut checkpoints = Vec::new();
        let mut buffer = [0_u8; 4];
        let total = checkpointed_copy(&mut reader, &mut writer, &mut buffer, 4, &mut |total| {
            checkpoints.push(total);
            Ok(())
        })
        .expect("empty copy succeeds");
        assert_eq!(total, 0);
        assert_eq!(writer, Vec::<u8>::new());
        assert_eq!(checkpoints, [0]);
    }

    #[test]
    fn one_big_chunk_can_cross_several_thresholds() {
        let mut reader = Cursor::new(vec![7_u8; 9]);
        let mut writer = Vec::new();
        let mut checkpoints = Vec::new();
        let mut buffer = [0_u8; 16];
        checkpointed_copy(&mut reader, &mut writer, &mut buffer, 3, &mut |total| {
            checkpoints.push(total);
            Ok(())
        })
        .expect("copy succeeds");
        // One 9-byte write crosses thresholds 3, 6 and 9; each reports
        // the same durable total, and no extra final callback fires.
        assert_eq!(checkpoints, [9, 9, 9]);
        assert_eq!(writer.len(), 9);
    }

    #[test]
    fn callback_failure_aborts_after_bytes_are_written() {
        let mut reader = Cursor::new(b"abcdefgh".to_vec());
        let mut writer = Vec::new();
        let mut checkpoints = Vec::new();
        let mut buffer = [0_u8; 4];
        let error = checkpointed_copy(&mut reader, &mut writer, &mut buffer, 4, &mut |total| {
            checkpoints.push(total);
            Err(io::Error::other("checkpoint store unavailable"))
        })
        .expect_err("callback failure aborts the copy");
        assert_eq!(error.to_string(), "checkpoint store unavailable");
        assert_eq!(checkpoints, [4]);
        assert_eq!(writer, b"abcd");
    }

    #[test]
    fn empty_buffer_is_invalid_input() {
        let mut reader = Cursor::new(b"data".to_vec());
        let mut writer = Vec::new();
        let error = checkpointed_copy(&mut reader, &mut writer, &mut [], 1, &mut |_total| Ok(()))
            .expect_err("empty buffer is rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(writer, Vec::<u8>::new());
    }
}
