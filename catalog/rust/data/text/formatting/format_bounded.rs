//! Render Rust formatting arguments under an explicit UTF-8 byte limit and distinguish formatter errors from budget failures.

use std::fmt::{self, Write};

/// Reason a bounded formatting request failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoundedFormatError {
    /// Next text fragment would exceed maximum output bytes.
    Budget,
    /// Output storage reservation failed.
    Capacity,
    /// Caller-supplied formatting implementation returned an error.
    Formatter,
}

struct Writer {
    text: String,
    limit: usize,
    failure: Option<BoundedFormatError>,
}

impl Write for Writer {
    fn write_str(&mut self, value: &str) -> fmt::Result {
        if self.failure.is_some() {
            return Err(fmt::Error);
        }
        if value.len() > self.limit.saturating_sub(self.text.len()) {
            self.failure = Some(BoundedFormatError::Budget);
            return Err(fmt::Error);
        }
        if self.text.try_reserve(value.len()).is_err() {
            self.failure = Some(BoundedFormatError::Capacity);
            return Err(fmt::Error);
        }
        self.text.push_str(value);
        Ok(())
    }
}

/// Format into a fresh string bounded by encoded byte length.
///
/// # Errors
/// Reports exceeded budget, storage failure or caller formatter failure.
pub fn format_bounded(
    arguments: fmt::Arguments<'_>,
    max_bytes: usize,
) -> Result<String, BoundedFormatError> {
    let mut writer = Writer {
        text: String::new(),
        limit: max_bytes,
        failure: None,
    };
    let outcome = fmt::write(&mut writer, arguments);
    match (outcome, writer.failure) {
        (_, Some(error)) => Err(error),
        (Ok(()), None) => Ok(writer.text),
        (Err(_), None) => Err(BoundedFormatError::Formatter),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_multiple_fragments_exactly_within_budget() {
        let label = "é";
        assert_eq!(
            format_bounded(format_args!("{label}{}", 3), 3),
            Ok(String::from("é3"))
        );
        assert_eq!(
            format_bounded(format_args!("{label}{}", 3), 2),
            Err(BoundedFormatError::Budget)
        );
    }

    #[test]
    fn distinguishes_custom_formatter_error_from_budget() {
        struct Broken;
        impl fmt::Display for Broken {
            fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
                formatter.write_str("prefix")?;
                Err(fmt::Error)
            }
        }
        assert_eq!(
            format_bounded(format_args!("{Broken}"), 10),
            Err(BoundedFormatError::Formatter)
        );
        assert_eq!(
            format_bounded(format_args!("{Broken}"), 2),
            Err(BoundedFormatError::Budget)
        );
    }

    #[test]
    fn handles_maximum_logical_limit_without_preallocating() {
        assert_eq!(
            format_bounded(format_args!("x"), usize::MAX),
            Ok(String::from("x"))
        );
    }
}
