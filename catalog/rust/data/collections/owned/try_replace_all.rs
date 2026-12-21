//! Stage fallible replacements for every slice element before committing them together.

use std::collections::TryReserveError;

/// Failure staging a complete set of replacement values.
#[derive(Debug)]
pub enum ReplaceAllIssue<T, E> {
    /// Value count exceeds caller budget.
    Budget,
    /// Working storage could not be allocated.
    Capacity(TryReserveError),
    /// Projection failed at this position, returning previously staged replacements.
    Projection {
        /// Original input position.
        index: usize,
        /// Successfully staged replacements before failure.
        staged: Vec<T>,
        /// Projection error.
        cause: E,
    },
}

/// Construct all new values before replacing original values.
///
/// Projection must not mutate borrowed records through interior mutability.
///
/// # Errors
/// Returns a budget or capacity error, or failed projection with partial staged values; original slice remains unchanged.
pub fn try_replace_all<T, E>(
    values: &mut [T],
    max_items: usize,
    mut project: impl FnMut(&T) -> Result<T, E>,
) -> Result<Vec<T>, ReplaceAllIssue<T, E>> {
    if values.len() > max_items {
        return Err(ReplaceAllIssue::Budget);
    }
    let mut staged = Vec::new();
    staged
        .try_reserve_exact(values.len())
        .map_err(ReplaceAllIssue::Capacity)?;
    let mut previous = Vec::new();
    previous
        .try_reserve_exact(values.len())
        .map_err(ReplaceAllIssue::Capacity)?;
    for (index, value) in values.iter().enumerate() {
        match project(value) {
            Ok(candidate) => staged.push(candidate),
            Err(cause) => {
                return Err(ReplaceAllIssue::Projection {
                    index,
                    staged,
                    cause,
                });
            }
        }
    }
    for (value, candidate) in values.iter_mut().zip(staged) {
        previous.push(std::mem::replace(value, candidate));
    }
    Ok(previous)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_old_owned_values_after_successful_batch_commit() {
        let mut values = [String::from("a"), String::from("b")];
        let previous = try_replace_all(&mut values, 2, |value| Ok::<_, ()>(value.to_uppercase()))
            .expect("valid");
        assert_eq!(values, ["A", "B"]);
        assert_eq!(previous, ["a", "b"]);
    }

    #[test]
    fn projection_failure_retains_staged_values_and_unchanged_originals() {
        let mut values = [String::from("a"), String::from("bad")];
        let result = try_replace_all(&mut values, 2, |value| {
            if value == "bad" {
                Err("failed")
            } else {
                Ok(value.to_uppercase())
            }
        });
        match result {
            Err(ReplaceAllIssue::Projection {
                index,
                staged,
                cause,
            }) => {
                assert_eq!(index, 1);
                assert_eq!(staged, ["A"]);
                assert_eq!(cause, "failed");
            }
            other => panic!("unexpected: {other:?}"),
        }
        assert_eq!(values, ["a", "bad"]);
    }
}
