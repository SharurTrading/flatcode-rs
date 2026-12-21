//! Provide deterministic scripted short reads, interruptions, I/O failures and EOF through the standard Read trait.

use std::{
    collections::VecDeque,
    io::{self, Read},
};

/// One scripted read step.
pub enum ReadStep {
    /// Bytes delivered until the step is consumed.
    Bytes(VecDeque<u8>),
    /// Next read returns this error kind.
    Error(io::ErrorKind),
    /// Source reaches clean EOF.
    End,
}

/// Deterministic Read implementation driven by owned scripted steps.
pub struct ScriptedReader {
    steps: VecDeque<ReadStep>,
    ended: bool,
}

impl ScriptedReader {
    /// Create a source with supplied read steps.
    #[must_use]
    pub const fn new(steps: VecDeque<ReadStep>) -> Self {
        Self {
            steps,
            ended: false,
        }
    }

    /// Report whether an explicit end has been reached.
    #[must_use]
    pub const fn is_exhausted(&self) -> bool {
        self.ended
    }
}

impl Read for ScriptedReader {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        if buffer.is_empty() || self.ended {
            return Ok(0);
        }
        loop {
            let Some(step) = self.steps.pop_front() else {
                return Err(io::Error::other(
                    "read script exhausted without explicit end",
                ));
            };
            match step {
                ReadStep::Bytes(mut bytes) => {
                    if bytes.is_empty() {
                        continue;
                    }
                    let count = buffer.len().min(bytes.len());
                    for (slot, byte) in buffer.iter_mut().zip(bytes.drain(..count)) {
                        *slot = byte;
                    }
                    if !bytes.is_empty() {
                        self.steps.push_front(ReadStep::Bytes(bytes));
                    }
                    return Ok(count);
                }
                ReadStep::Error(kind) => return Err(kind.into()),
                ReadStep::End => {
                    self.ended = true;
                    return Ok(0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_step_bytes_across_smaller_destination_buffers() {
        let mut reader = ScriptedReader::new(VecDeque::from([
            ReadStep::Bytes(VecDeque::from([1, 2, 3])),
            ReadStep::End,
        ]));
        let mut buffer = [0; 2];
        assert_eq!(reader.read(&mut buffer).expect("first"), 2);
        assert_eq!(buffer, [1, 2]);
        assert_eq!(reader.read(&mut buffer).expect("second"), 1);
        assert_eq!(buffer[0], 3);
        assert_eq!(reader.read(&mut buffer).expect("EOF"), 0);
        assert!(reader.is_exhausted());
    }

    #[test]
    fn modeled_io_error_does_not_become_clean_end() {
        let mut reader = ScriptedReader::new(VecDeque::from([
            ReadStep::Error(io::ErrorKind::Interrupted),
            ReadStep::Bytes(VecDeque::from([8])),
        ]));
        let mut buffer = [0];
        assert_eq!(
            reader.read(&mut buffer).expect_err("interrupt").kind(),
            io::ErrorKind::Interrupted
        );
        assert_eq!(reader.read(&mut buffer).expect("data"), 1);
        assert_eq!(buffer, [8]);
        assert_eq!(
            reader.read(&mut buffer).expect_err("missing end").kind(),
            io::ErrorKind::Other
        );
    }

    #[test]
    fn empty_destination_does_not_consume_script_step() {
        let mut reader =
            ScriptedReader::new(VecDeque::from([ReadStep::Error(io::ErrorKind::TimedOut)]));
        assert_eq!(reader.read(&mut []).expect("empty"), 0);
        assert_eq!(
            reader.read(&mut [0]).expect_err("timeout").kind(),
            io::ErrorKind::TimedOut
        );
    }
}
