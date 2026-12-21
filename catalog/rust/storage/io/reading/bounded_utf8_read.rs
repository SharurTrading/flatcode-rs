//! Read complete bounded UTF-8 text with distinct storage and decoding failures.

use crate::bounded_read_to_end::{BoundedReadFailure, bounded_read_to_end};
use std::io::Read;

/// Failure reading or decoding a bounded text resource.
#[derive(Debug)]
pub enum TextReadError {
    /// Read did not reach clean EOF within the byte ceiling.
    Read(BoundedReadFailure),
    /// Complete bytes were received but are not valid UTF-8.
    Utf8(std::string::FromUtf8Error),
}

impl std::fmt::Display for TextReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Read(cause) => write!(f, "text read failed: {cause}"),
            Self::Utf8(cause) => write!(f, "text is not valid UTF-8: {cause}"),
        }
    }
}
impl std::error::Error for TextReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(cause) => Some(cause),
            Self::Utf8(cause) => Some(cause),
        }
    }
}

/// Read and decode a bounded UTF-8 resource.
///
/// # Errors
/// Returns a bounded-read error or original UTF-8 decoding error with its owned byte buffer.
pub fn bounded_utf8_read(reader: &mut impl Read, limit: usize) -> Result<String, TextReadError> {
    let bytes = bounded_read_to_end(reader, limit).map_err(TextReadError::Read)?;
    String::from_utf8(bytes).map_err(TextReadError::Utf8)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_encoded_byte_limit_before_decoding() {
        let text = "日";
        assert_eq!(
            bounded_utf8_read(&mut text.as_bytes(), 3).expect("valid"),
            text
        );
        assert!(matches!(
            bounded_utf8_read(&mut text.as_bytes(), 2),
            Err(TextReadError::Read(_))
        ));
    }

    #[test]
    fn invalid_utf8_error_returns_original_bytes() {
        let result = bounded_utf8_read(&mut &[0xff, 0x61][..], 2);
        let Err(TextReadError::Utf8(error)) = result else {
            panic!("expected UTF-8 failure")
        };
        assert_eq!(error.into_bytes(), [0xff, 0x61]);
    }
}
