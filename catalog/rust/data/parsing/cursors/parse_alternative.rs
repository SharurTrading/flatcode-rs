//! Try one parser branch and fall back only when that branch explicitly reports no match.

use crate::token_cursor::TokenCursor;

/// Result of attempting one grammar branch.
#[derive(Debug, PartialEq, Eq)]
pub enum BranchError<E> {
    /// Branch did not recognize the current syntax.
    NoMatch,
    /// Branch recognized syntax but input was invalid.
    Invalid(E),
}

/// Attempt the first grammar branch, then the second only on explicit no-match.
///
/// # Errors
/// Returns the invalid branch error or absence of either matching branch; cursor position is restored on failure.
pub fn parse_alternative<'a, T, R, E>(
    cursor: &mut TokenCursor<'a, T>,
    first: impl FnOnce(&mut TokenCursor<'a, T>) -> Result<R, BranchError<E>>,
    second: impl FnOnce(&mut TokenCursor<'a, T>) -> Result<R, BranchError<E>>,
) -> Result<R, BranchError<E>> {
    match cursor.attempt(first) {
        Ok(value) => Ok(value),
        Err(BranchError::Invalid(error)) => Err(BranchError::Invalid(error)),
        Err(BranchError::NoMatch) => cursor.attempt(second),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_match_rolls_back_then_tries_fallback() {
        let mut cursor = TokenCursor::new(&[1, 2]);
        let result = parse_alternative(
            &mut cursor,
            |trial| {
                assert_eq!(trial.next_token(), Some(&1));
                Err::<u8, BranchError<()>>(BranchError::NoMatch)
            },
            |trial| {
                assert_eq!(trial.position(), 0);
                Ok(*trial.next_token().expect("present"))
            },
        );
        assert_eq!(result, Ok(1));
        assert_eq!(cursor.position(), 1);
    }

    #[test]
    fn recognized_invalid_branch_does_not_execute_fallback() {
        let mut cursor = TokenCursor::new(&[1, 2]);
        let result = parse_alternative(
            &mut cursor,
            |trial| {
                assert_eq!(trial.next_token(), Some(&1));
                Err::<u8, _>(BranchError::Invalid("malformed"))
            },
            |_| panic!("invalid branch cannot fall back"),
        );
        assert_eq!(result, Err(BranchError::Invalid("malformed")));
        assert_eq!(cursor.position(), 0);
    }
}
