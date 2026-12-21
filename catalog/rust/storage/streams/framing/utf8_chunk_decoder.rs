//! Decode UTF-8 from arbitrary byte-chunk boundaries while retaining incomplete final scalars.

/// Final bytes did not complete their UTF-8 scalar.
#[derive(Debug, PartialEq, Eq)]
pub struct IncompleteUtf8 {
    /// Number of retained, incomplete bytes.
    pub pending_bytes: usize,
}

/// Incremental UTF-8 decoder retaining at most one incomplete scalar.
#[derive(Default)]
pub struct Utf8ChunkDecoder {
    pending: Vec<u8>,
}

impl Utf8ChunkDecoder {
    /// Decode every complete scalar and retain an incomplete trailing scalar.
    ///
    /// # Errors
    /// Returns a UTF-8 error for malformed input without altering previous state.
    pub fn push(&mut self, bytes: &[u8]) -> Result<String, std::str::Utf8Error> {
        let mut joined = self.pending.clone();
        joined.extend_from_slice(bytes);
        match std::str::from_utf8(&joined) {
            Ok(text) => {
                self.pending.clear();
                Ok(text.to_owned())
            }
            Err(error) if error.error_len().is_none() => {
                let (valid, pending) = joined.split_at(error.valid_up_to());
                let text = std::str::from_utf8(valid)?.to_owned();
                self.pending = pending.to_vec();
                Ok(text)
            }
            Err(error) => Err(error),
        }
    }

    /// Return the number of bytes retained for a partially received scalar.
    #[must_use]
    pub fn pending_bytes(&self) -> usize {
        self.pending.len()
    }

    /// Confirm that no incomplete UTF-8 scalar remains.
    ///
    /// # Errors
    /// Returns the pending byte count if input ended inside a scalar.
    pub fn finish(&self) -> Result<(), IncompleteUtf8> {
        if self.pending.is_empty() {
            Ok(())
        } else {
            Err(IncompleteUtf8 {
                pending_bytes: self.pending.len(),
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_scalar_split_across_chunks() {
        let mut decoder = Utf8ChunkDecoder::default();
        assert_eq!(decoder.push(&[b'a', 0xf0, 0x9f]), Ok(String::from("a")));
        assert_eq!(decoder.pending_bytes(), 2);
        assert_eq!(decoder.push(&[0x98, 0x80, b'z']), Ok(String::from("😀z")));
        assert_eq!(decoder.finish(), Ok(()));
    }

    #[test]
    fn malformed_chunk_leaves_partial_scalar_available_for_retry() {
        let mut decoder = Utf8ChunkDecoder::default();
        assert_eq!(decoder.push(&[0xc3]), Ok(String::new()));
        assert_eq!(decoder.finish(), Err(IncompleteUtf8 { pending_bytes: 1 }));
        assert!(decoder.push(b"x").is_err());
        assert_eq!(decoder.pending_bytes(), 1);
        assert_eq!(decoder.push(&[0xa9]), Ok(String::from("é")));
        assert_eq!(decoder.finish(), Ok(()));
    }

    #[test]
    fn handles_all_partitions_of_utf8_fixture() {
        let fixture = "abcø日😀z";
        for split in 0..=fixture.len() {
            let mut decoder = Utf8ChunkDecoder::default();
            let mut text = decoder
                .push(&fixture.as_bytes()[..split])
                .expect("valid prefix");
            text.push_str(
                &decoder
                    .push(&fixture.as_bytes()[split..])
                    .expect("valid suffix"),
            );
            assert_eq!(text, fixture);
            assert_eq!(decoder.finish(), Ok(()));
        }
    }
}
