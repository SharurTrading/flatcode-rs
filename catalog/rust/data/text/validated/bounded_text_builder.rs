//! Construct UTF-8 text under a fixed byte budget with atomic fragment and line append operations.

/// Text append refusal.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextAppendError {
    /// Appended content would exceed configured byte limit.
    Budget,
    /// Storage reservation or length arithmetic failed.
    Capacity,
}

/// Failure staging or appending a formatted value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatAppendError {
    /// Formatting failed or exceeded remaining text budget.
    Format(crate::format_bounded::BoundedFormatError),
    /// Final append could not allocate storage.
    Append(TextAppendError),
}

/// Byte-budgeted UTF-8 text builder.
pub struct BoundedTextBuilder {
    text: String,
    max_bytes: usize,
}

impl BoundedTextBuilder {
    /// Create an empty builder without preallocating the configured budget.
    #[must_use]
    pub const fn new(max_bytes: usize) -> Self {
        Self {
            text: String::new(),
            max_bytes,
        }
    }

    fn reserve(&mut self, additional: usize) -> Result<(), TextAppendError> {
        if additional > self.max_bytes.saturating_sub(self.text.len()) {
            return Err(TextAppendError::Budget);
        }
        self.text
            .try_reserve(additional)
            .map_err(|_| TextAppendError::Capacity)
    }

    /// Append a text fragment.
    ///
    /// # Errors
    /// Returns budget or storage error without appending any part of the fragment.
    pub fn append(&mut self, fragment: &str) -> Result<(), TextAppendError> {
        self.reserve(fragment.len())?;
        self.text.push_str(fragment);
        Ok(())
    }

    /// Append a text fragment and a single LF terminator.
    ///
    /// # Errors
    /// Returns budget or storage error without appending the fragment or terminator.
    pub fn append_line(&mut self, line: &str) -> Result<(), TextAppendError> {
        let additional = line.len().checked_add(1).ok_or(TextAppendError::Capacity)?;
        self.reserve(additional)?;
        self.text.push_str(line);
        self.text.push('\n');
        Ok(())
    }

    /// Stage formatted text within the remaining byte budget and append only on complete success.
    ///
    /// # Errors
    /// Reports a formatting failure or final storage reservation failure without mutating the builder.
    pub fn append_format(
        &mut self,
        args: std::fmt::Arguments<'_>,
    ) -> Result<(), FormatAppendError> {
        let remaining = self.max_bytes.saturating_sub(self.text.len());
        let output = crate::format_bounded::format_bounded(args, remaining)
            .map_err(FormatAppendError::Format)?;
        self.append(&output).map_err(FormatAppendError::Append)
    }

    /// Borrow the accumulated text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Consume the builder and return the completed text.
    #[must_use]
    pub fn into_string(self) -> String {
        self.text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_utf8_byte_budget_and_rejects_whole_line() {
        let mut builder = BoundedTextBuilder::new(4);
        assert_eq!(builder.append("é"), Ok(()));
        assert_eq!(builder.append_line("xy"), Err(TextAppendError::Budget));
        assert_eq!(builder.as_str(), "é");
        assert_eq!(builder.append_line("x"), Ok(()));
        assert_eq!(builder.into_string(), "éx\n");
    }

    #[test]
    fn does_not_allocate_proportional_to_declared_maximum() {
        let mut builder = BoundedTextBuilder::new(usize::MAX);
        assert_eq!(builder.append("x"), Ok(()));
        assert_eq!(builder.as_str(), "x");
    }

    #[test]
    fn formatted_append_is_atomic_across_fragments() {
        let mut builder = BoundedTextBuilder::new(4);
        assert_eq!(builder.append("a"), Ok(()));
        assert_eq!(builder.append_format(format_args!("{}{}", "bc", 9)), Ok(()));
        assert_eq!(
            builder.append_format(format_args!("{}{}", "x", "y")),
            Err(FormatAppendError::Format(
                crate::format_bounded::BoundedFormatError::Budget
            ))
        );
        assert_eq!(builder.as_str(), "abc9");
    }
}
