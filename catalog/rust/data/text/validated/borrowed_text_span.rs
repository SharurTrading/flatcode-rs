//! Retain checked source byte coordinates and a borrowed view of complete UTF-8 text.

use std::ops::Range;

/// Invalid byte span.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpanError {
    /// Byte range is inverted or outside its containing source.
    Bounds,
    /// Byte range starts or ends inside a Unicode scalar.
    Boundary,
}

/// Validated borrowed source range.
#[derive(Debug)]
pub struct BorrowedTextSpan<'a> {
    source: &'a str,
    range: Range<usize>,
}

impl<'a> BorrowedTextSpan<'a> {
    /// Validate a source-relative UTF-8 byte range.
    ///
    /// # Errors
    /// Rejects malformed bounds or incomplete scalar boundaries.
    pub fn new(source: &'a str, range: Range<usize>) -> Result<Self, SpanError> {
        if range.start > range.end || range.end > source.len() {
            return Err(SpanError::Bounds);
        }
        if !source.is_char_boundary(range.start) || !source.is_char_boundary(range.end) {
            return Err(SpanError::Boundary);
        }
        Ok(Self { source, range })
    }

    /// Borrow the text within the validated source span.
    #[must_use]
    pub fn text(&self) -> &'a str {
        &self.source[self.range.clone()]
    }

    /// Return source-relative byte coordinates.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        self.range.clone()
    }

    /// Validate a parent-relative subspan.
    ///
    /// # Errors
    /// Rejects a subspan outside this range or inside an encoded scalar.
    pub fn subspan(&self, relative: Range<usize>) -> Result<Self, SpanError> {
        if relative.start > relative.end || relative.end > self.range.len() {
            return Err(SpanError::Bounds);
        }
        let start = self
            .range
            .start
            .checked_add(relative.start)
            .ok_or(SpanError::Bounds)?;
        let end = self
            .range
            .start
            .checked_add(relative.end)
            .ok_or(SpanError::Bounds)?;
        Self::new(self.source, start..end)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subspan_retains_original_coordinates_and_borrowed_text() {
        let source = String::from("a日éb");
        let outer = BorrowedTextSpan::new(&source, 1..6).expect("valid");
        let inner = outer.subspan(3..5).expect("valid");
        assert_eq!(inner.range(), 4..6);
        assert_eq!(inner.text(), "é");
        assert!(std::ptr::eq(
            inner.text(),
            std::ptr::from_ref(&source[4..6])
        ));
    }

    #[test]
    fn distinguishes_bounds_from_utf8_boundary_failure() {
        assert_eq!(
            BorrowedTextSpan::new("é", 0..3).err(),
            Some(SpanError::Bounds)
        );
        assert_eq!(
            BorrowedTextSpan::new("é", 1..2).err(),
            Some(SpanError::Boundary)
        );
        let outer = BorrowedTextSpan::new("abc", 1..2).expect("valid");
        assert_eq!(outer.subspan(0..2).err(), Some(SpanError::Bounds));
    }
}
