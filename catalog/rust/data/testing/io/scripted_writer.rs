//! Provide a deterministic standard Write implementation with scripted partial writes, zero writes and errors.

use std::{
    collections::VecDeque,
    io::{self, Write},
    num::NonZeroUsize,
};

/// One expected write outcome.
pub enum WriteStep {
    /// Accept at most the declared positive number of supplied bytes.
    Accept(NonZeroUsize),
    /// Acknowledge zero bytes on a nonempty write.
    Zero,
    /// Return a modeled I/O error.
    Error(io::ErrorKind),
}

/// Deterministic writer retaining only acknowledged output.
pub struct ScriptedWriter {
    steps: VecDeque<WriteStep>,
    accepted: Vec<u8>,
}

impl ScriptedWriter {
    /// Create a writer with the supplied ordered write outcomes.
    #[must_use]
    pub const fn new(steps: VecDeque<WriteStep>) -> Self {
        Self {
            steps,
            accepted: Vec::new(),
        }
    }

    /// Borrow all successfully acknowledged bytes.
    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.accepted
    }

    /// Number of remaining scripted operations.
    #[must_use]
    pub fn remaining_steps(&self) -> usize {
        self.steps.len()
    }
}

impl Write for ScriptedWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        match self.steps.pop_front() {
            Some(WriteStep::Accept(maximum)) => {
                let count = buffer.len().min(maximum.get());
                if let Err(cause) = self.accepted.try_reserve(count) {
                    self.steps.push_front(WriteStep::Accept(maximum));
                    return Err(io::Error::other(cause));
                }
                self.accepted.extend_from_slice(&buffer[..count]);
                Ok(count)
            }
            Some(WriteStep::Zero) => Ok(0),
            Some(WriteStep::Error(kind)) => Err(kind.into()),
            None => Err(io::Error::other("write script exhausted")),
        }
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_only_acknowledged_prefixes_and_models_errors() {
        let mut writer = ScriptedWriter::new(VecDeque::from([
            WriteStep::Accept(NonZeroUsize::new(2).expect("positive")),
            WriteStep::Error(io::ErrorKind::WouldBlock),
            WriteStep::Accept(NonZeroUsize::new(3).expect("positive")),
        ]));
        assert_eq!(writer.write(b"abcde").expect("short"), 2);
        assert_eq!(
            writer.write(b"cde").expect_err("blocked").kind(),
            io::ErrorKind::WouldBlock
        );
        assert_eq!(writer.bytes(), b"ab");
        assert_eq!(writer.write(b"cde").expect("retry"), 3);
        assert_eq!(writer.bytes(), b"abcde");
        assert_eq!(writer.remaining_steps(), 0);
    }

    #[test]
    fn empty_writes_and_flush_do_not_consume_steps() {
        let mut writer = ScriptedWriter::new(VecDeque::from([WriteStep::Zero]));
        assert_eq!(writer.write(b"").expect("empty"), 0);
        writer.flush().expect("flush");
        assert_eq!(writer.remaining_steps(), 1);
        assert_eq!(writer.write(b"x").expect("zero"), 0);
        assert_eq!(
            writer.write(b"x").expect_err("exhausted").kind(),
            io::ErrorKind::Other
        );
    }
}
