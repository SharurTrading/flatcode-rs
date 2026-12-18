//! Shared delimiter and newline configuration for byte-oriented CSV.

/// Record terminator used when emitting a delimited file.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CsvLineEnding {
    /// Line feed.
    Lf,
    /// Carriage return followed by line feed.
    CrLf,
}

/// Delimited records with double-quote escaping and a one-byte delimiter.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CsvDialect {
    delimiter: u8,
    ending: CsvLineEnding,
}

impl Default for CsvDialect {
    fn default() -> Self {
        Self {
            delimiter: b',',
            ending: CsvLineEnding::CrLf,
        }
    }
}

impl CsvDialect {
    /// Constructs a dialect with a printable ASCII delimiter other than quote,
    /// or a horizontal tab. Parsing accepts LF and CRLF regardless of output ending.
    #[must_use]
    pub const fn new(delimiter: u8, ending: CsvLineEnding) -> Option<Self> {
        if delimiter == b'\t' || (delimiter >= b' ' && delimiter <= b'~' && delimiter != b'"') {
            Some(Self { delimiter, ending })
        } else {
            None
        }
    }

    /// Returns the field delimiter.
    #[must_use]
    pub const fn delimiter(self) -> u8 {
        self.delimiter
    }

    /// Returns the record terminator bytes.
    #[must_use]
    pub const fn terminator(self) -> &'static [u8] {
        match self.ending {
            CsvLineEnding::Lf => b"\n",
            CsvLineEnding::CrLf => b"\r\n",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_dialect_uses_comma_and_crlf() {
        assert_eq!(CsvDialect::default().delimiter(), b',');
        assert_eq!(CsvDialect::default().terminator(), b"\r\n");
    }

    #[test]
    fn supports_tab_and_semicolon_delimiters_with_lf() {
        assert_eq!(
            CsvDialect::new(b'\t', CsvLineEnding::Lf)
                .expect("tab is a valid delimiter")
                .terminator(),
            b"\n"
        );
        assert!(CsvDialect::new(b';', CsvLineEnding::Lf).is_some());
    }

    #[test]
    fn rejects_reserved_and_invalid_delimiter_bytes() {
        for byte in [b'"', b'\n', b'\r', 0, 127, 255] {
            assert_eq!(CsvDialect::new(byte, CsvLineEnding::Lf), None);
        }
    }
}
