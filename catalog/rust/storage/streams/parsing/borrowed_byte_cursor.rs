//! Borrow a byte buffer through a checked cursor with atomic reads and explicit clean-end distinction.

/// Failure reading the requested data.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CursorError {
    /// Buffer ended before the requested bytes.
    Truncated {
        /// Original read start.
        offset: usize,
        /// Requested bytes.
        requested: usize,
        /// Available bytes.
        available: usize,
    },
    /// Frame payload exceeds caller limit.
    PayloadLimit {
        /// Declared payload length.
        declared: u32,
        /// Configured maximum payload bytes.
        maximum: usize,
    },
    /// Requested position or length cannot fit host representation.
    Overflow,
}

/// Borrowed cursor with checked, nonmutating failures.
pub struct BorrowedByteCursor<'a> {
    bytes: &'a [u8],
    position: usize,
}

impl<'a> BorrowedByteCursor<'a> {
    /// Create a cursor positioned before the first byte.
    #[must_use]
    pub const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, position: 0 }
    }

    /// Return the current byte offset.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.position
    }

    /// Borrow the next count bytes and advance only if they all exist.
    ///
    /// # Errors
    /// Returns truncation or integer overflow without advancing.
    pub fn take(&mut self, count: usize) -> Result<&'a [u8], CursorError> {
        let end = self
            .position
            .checked_add(count)
            .ok_or(CursorError::Overflow)?;
        let data = self
            .bytes
            .get(self.position..end)
            .ok_or(CursorError::Truncated {
                offset: self.position,
                requested: count,
                available: self.bytes.len().saturating_sub(self.position),
            })?;
        self.position = end;
        Ok(data)
    }

    /// Read a little-endian 16-bit value.
    ///
    /// # Errors
    /// Returns truncation without advancing.
    pub fn read_u16_le(&mut self) -> Result<u16, CursorError> {
        let bytes = self
            .take(2)?
            .try_into()
            .map_err(|_| CursorError::Overflow)?;
        Ok(u16::from_le_bytes(bytes))
    }

    /// Read a little-endian 32-bit value.
    ///
    /// # Errors
    /// Returns truncation without advancing.
    pub fn read_u32_le(&mut self) -> Result<u32, CursorError> {
        let bytes = self
            .take(4)?
            .try_into()
            .map_err(|_| CursorError::Overflow)?;
        Ok(u32::from_le_bytes(bytes))
    }

    /// Read one little-endian u32 length-prefixed payload, or None at a clean end.
    ///
    /// # Errors
    /// Reports truncated or oversized frames without advancing the original cursor.
    pub fn next_length_prefixed(
        &mut self,
        max_payload: usize,
    ) -> Result<Option<&'a [u8]>, CursorError> {
        if self.position == self.bytes.len() {
            return Ok(None);
        }
        let mut trial = Self {
            bytes: self.bytes,
            position: self.position,
        };
        let declared = trial.read_u32_le()?;
        let length = usize::try_from(declared).map_err(|_| CursorError::Overflow)?;
        if length > max_payload {
            return Err(CursorError::PayloadLimit {
                declared,
                maximum: max_payload,
            });
        }
        let payload = trial.take(length)?;
        self.position = trial.position;
        Ok(Some(payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_fixed_width_values_and_preserves_cursor_on_truncation() {
        let mut cursor = BorrowedByteCursor::new(&[1, 2, 3]);
        assert_eq!(cursor.read_u16_le(), Ok(0x0201));
        assert_eq!(cursor.position(), 2);
        assert_eq!(
            cursor.read_u16_le(),
            Err(CursorError::Truncated {
                offset: 2,
                requested: 2,
                available: 1
            })
        );
        assert_eq!(cursor.position(), 2);
        assert_eq!(cursor.take(1), Ok(&[3][..]));
    }

    #[test]
    fn distinguishes_zero_length_frame_clean_end_and_partial_frame() {
        let mut cursor = BorrowedByteCursor::new(&[0, 0, 0, 0]);
        assert_eq!(cursor.next_length_prefixed(0), Ok(Some(&[][..])));
        assert_eq!(cursor.next_length_prefixed(0), Ok(None));
        let mut partial = BorrowedByteCursor::new(&[1, 0]);
        assert_eq!(
            partial.next_length_prefixed(5),
            Err(CursorError::Truncated {
                offset: 0,
                requested: 4,
                available: 2
            })
        );
        assert_eq!(partial.position(), 0);
    }

    #[test]
    fn oversized_frame_leaves_cursor_available_for_retry() {
        let mut cursor = BorrowedByteCursor::new(&[2, 0, 0, 0, 8, 9]);
        assert_eq!(
            cursor.next_length_prefixed(1),
            Err(CursorError::PayloadLimit {
                declared: 2,
                maximum: 1
            })
        );
        assert_eq!(cursor.position(), 0);
        assert_eq!(cursor.next_length_prefixed(2), Ok(Some(&[8, 9][..])));
    }
}
