//! Navigate a borrowed token sequence and restore cursor state when a speculative fallible parse rejects.

/// Requested token span is unavailable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TokenEnd {
    /// Original cursor position.
    pub position: usize,
    /// Requested token count.
    pub requested: usize,
    /// Available remaining tokens.
    pub available: usize,
}

/// Borrowed parser cursor with checked token consumption.
pub struct TokenCursor<'a, T> {
    tokens: &'a [T],
    position: usize,
}

impl<'a, T> TokenCursor<'a, T> {
    /// Create a cursor at the beginning of the token slice.
    #[must_use]
    pub const fn new(tokens: &'a [T]) -> Self {
        Self {
            tokens,
            position: 0,
        }
    }

    /// Return the current token offset.
    #[must_use]
    pub const fn position(&self) -> usize {
        self.position
    }

    /// Borrow the next token without consuming it.
    #[must_use]
    pub fn peek(&self) -> Option<&'a T> {
        self.tokens.get(self.position)
    }

    /// Consume and borrow the next token.
    pub fn next_token(&mut self) -> Option<&'a T> {
        let value = self.peek()?;
        self.position = self.position.checked_add(1)?;
        Some(value)
    }

    /// Consume an exact token span without advancing on insufficient input.
    ///
    /// # Errors
    /// Reports requested and available token counts.
    pub fn take(&mut self, count: usize) -> Result<&'a [T], TokenEnd> {
        let error = TokenEnd {
            position: self.position,
            requested: count,
            available: self.tokens.len().saturating_sub(self.position),
        };
        let end = self.position.checked_add(count).ok_or(error)?;
        let tokens = self.tokens.get(self.position..end).ok_or(error)?;
        self.position = end;
        Ok(tokens)
    }

    /// Run a speculative cursor operation and restore the original cursor on its returned error.
    ///
    /// # Errors
    /// Propagates the original parser error without committing cursor changes.
    pub fn attempt<R, E>(
        &mut self,
        operation: impl FnOnce(&mut Self) -> Result<R, E>,
    ) -> Result<R, E> {
        let mut trial = Self {
            tokens: self.tokens,
            position: self.position,
        };
        let value = operation(&mut trial)?;
        *self = trial;
        Ok(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_speculative_parse_restores_original_position() {
        let tokens = [1, 2, 3];
        let mut cursor = TokenCursor::new(&tokens);
        assert_eq!(cursor.next_token(), Some(&1));
        let result = cursor.attempt(|trial| {
            assert_eq!(trial.take(2), Ok(&tokens[1..]));
            Err::<(), _>("not this grammar")
        });
        assert_eq!(result, Err("not this grammar"));
        assert_eq!(cursor.position(), 1);
        assert_eq!(cursor.peek(), Some(&2));
    }

    #[test]
    fn failed_attempt_restores_even_a_replaced_cursor() {
        let tokens = [1, 2, 3];
        let alternate = [4];
        let mut cursor = TokenCursor::new(&tokens);
        assert_eq!(cursor.next_token(), Some(&1));
        let result = cursor.attempt(|trial| {
            *trial = TokenCursor::new(&alternate);
            Err::<(), _>("invalid")
        });
        assert_eq!(result, Err("invalid"));
        assert_eq!(cursor.position(), 1);
        assert_eq!(cursor.take(2), Ok(&tokens[1..]));
    }

    #[test]
    fn successful_attempt_commits_position_and_borrowed_output() {
        let tokens = [String::from("a"), String::from("b")];
        let mut cursor = TokenCursor::new(&tokens);
        let output = cursor.attempt(|trial| trial.take(1)).expect("valid");
        assert!(std::ptr::eq(
            std::ptr::from_ref(&output[0]),
            std::ptr::from_ref(&tokens[0])
        ));
        assert_eq!(cursor.position(), 1);
    }

    #[test]
    fn insufficient_span_is_a_typed_failure_not_clean_end() {
        let mut cursor = TokenCursor::new(&[1, 2]);
        assert_eq!(
            cursor.take(3),
            Err(TokenEnd {
                position: 0,
                requested: 3,
                available: 2
            })
        );
        assert_eq!(cursor.position(), 0);
        assert_eq!(cursor.take(2), Ok(&[1, 2][..]));
        assert_eq!(cursor.next_token(), None);
    }
}
