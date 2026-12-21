//! Index LF-separated source lines once and convert between UTF-8 byte positions and Unicode scalar columns.

/// Why a line index could not be constructed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineIndexError {
    /// Number of logical lines exceeds caller budget.
    Budget,
    /// Index allocation or arithmetic failed.
    Capacity,
}

/// Invalid byte or source coordinate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoordinateError {
    /// Byte offset exceeds the source size.
    Offset,
    /// Byte offset lies within an encoded scalar.
    Boundary,
    /// Logical line does not exist.
    Line,
    /// Scalar column falls beyond the requested line.
    Column,
}

/// Borrowed text and its logical line-start offsets.
pub struct Utf8LineIndex<'a> {
    text: &'a str,
    starts: Vec<usize>,
}

impl<'a> Utf8LineIndex<'a> {
    /// Index line starts within a caller-supplied line budget.
    ///
    /// # Errors
    /// Returns exceeded line limit or inability to allocate offsets.
    pub fn new(text: &'a str, max_lines: usize) -> Result<Self, LineIndexError> {
        if max_lines == 0 {
            return Err(LineIndexError::Budget);
        }
        let mut starts = Vec::new();
        starts
            .try_reserve(1)
            .map_err(|_| LineIndexError::Capacity)?;
        starts.push(0);
        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                if starts.len() >= max_lines {
                    return Err(LineIndexError::Budget);
                }
                starts
                    .try_reserve(1)
                    .map_err(|_| LineIndexError::Capacity)?;
                starts.push(index.checked_add(1).ok_or(LineIndexError::Capacity)?);
            }
        }
        Ok(Self { text, starts })
    }

    /// Return total logical lines.
    #[must_use]
    pub fn line_count(&self) -> usize {
        self.starts.len()
    }

    /// Map a byte offset to a logical line and Unicode scalar column.
    ///
    /// # Errors
    /// Rejects an out-of-source byte offset or one within a UTF-8 scalar.
    pub fn byte_to_line_column(&self, offset: usize) -> Result<(usize, usize), CoordinateError> {
        if offset > self.text.len() {
            return Err(CoordinateError::Offset);
        }
        if !self.text.is_char_boundary(offset) {
            return Err(CoordinateError::Boundary);
        }
        let line = self
            .starts
            .partition_point(|&start| start <= offset)
            .checked_sub(1)
            .ok_or(CoordinateError::Line)?;
        let start = *self.starts.get(line).ok_or(CoordinateError::Line)?;
        let column = self
            .text
            .get(start..offset)
            .ok_or(CoordinateError::Boundary)?
            .chars()
            .count();
        Ok((line, column))
    }

    /// Map logical line and Unicode scalar column to a byte offset.
    ///
    /// # Errors
    /// Reports a missing line or column outside the requested line.
    pub fn line_column_to_byte(
        &self,
        line: usize,
        column: usize,
    ) -> Result<usize, CoordinateError> {
        let start = *self.starts.get(line).ok_or(CoordinateError::Line)?;
        let end = match line.checked_add(1).and_then(|index| self.starts.get(index)) {
            Some(&next) => next.checked_sub(1).ok_or(CoordinateError::Line)?,
            None => self.text.len(),
        };
        let segment = self.text.get(start..end).ok_or(CoordinateError::Boundary)?;
        let relative = segment
            .char_indices()
            .map(|(offset, _)| offset)
            .chain(std::iter::once(segment.len()))
            .nth(column)
            .ok_or(CoordinateError::Column)?;
        start.checked_add(relative).ok_or(CoordinateError::Offset)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_all_byte_boundaries_in_multiline_unicode_text() {
        let text = "å\n日x\n";
        let index = Utf8LineIndex::new(text, 3).expect("valid");
        assert_eq!(index.line_count(), 3);
        for offset in 0..=text.len() {
            if text.is_char_boundary(offset) {
                let (line, column) = index.byte_to_line_column(offset).expect("valid boundary");
                assert_eq!(index.line_column_to_byte(line, column), Ok(offset));
            }
        }
    }

    #[test]
    fn distinguishes_invalid_offset_boundary_line_and_column() {
        let index = Utf8LineIndex::new("é\n", 2).expect("valid");
        assert_eq!(index.byte_to_line_column(4), Err(CoordinateError::Offset));
        assert_eq!(index.byte_to_line_column(1), Err(CoordinateError::Boundary));
        assert_eq!(index.line_column_to_byte(3, 0), Err(CoordinateError::Line));
        assert_eq!(
            index.line_column_to_byte(0, 2),
            Err(CoordinateError::Column)
        );
    }

    #[test]
    fn enforces_line_index_limit_without_counting_terminal_line_as_absence() {
        assert!(matches!(
            Utf8LineIndex::new("a\n", 1),
            Err(LineIndexError::Budget)
        ));
        assert_eq!(
            Utf8LineIndex::new("", 1)
                .expect("one empty line")
                .line_count(),
            1
        );
    }
}
