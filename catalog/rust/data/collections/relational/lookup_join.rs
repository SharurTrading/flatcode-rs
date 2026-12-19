//! Many-to-one left lookup that rejects ambiguous matches.

use crate::unique_key_index::{DuplicatePosition, unique_key_index};

/// Attaches at most one reference to each input row, preserving input order.
///
/// # Errors
/// A duplicate reference key makes the lookup ambiguous.
pub fn lookup_join<'a, L, R, K: Ord>(
    left: &'a [L],
    right: &'a [R],
    mut left_key: impl FnMut(&L) -> K,
    right_key: impl FnMut(&R) -> K,
) -> Result<Vec<(&'a L, Option<&'a R>)>, DuplicatePosition> {
    let index = unique_key_index(right, right_key)?;
    Ok(left
        .iter()
        .map(|row| {
            (
                row,
                index
                    .get(&left_key(row))
                    .and_then(|position| right.get(*position)),
            )
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_repeated_customers_and_retains_unmatched_orders() {
        let orders = [(1, "a"), (2, "b"), (3, "a")];
        let customers = [("a", "Alice")];
        assert_eq!(
            lookup_join(&orders, &customers, |row| row.1, |row| row.0),
            Ok(vec![
                (&orders[0], Some(&customers[0])),
                (&orders[1], None),
                (&orders[2], Some(&customers[0]))
            ])
        );
    }

    #[test]
    fn rejects_duplicate_reference_even_for_empty_left() {
        assert_eq!(
            lookup_join(&[] as &[u8], &[1, 1], |id| *id, |id| *id),
            Err(DuplicatePosition {
                first: 0,
                repeated: 1
            })
        );
    }

    #[test]
    fn empty_reference_preserves_input() {
        assert_eq!(
            lookup_join(&[1], &[] as &[u8], |id| *id, |id| *id),
            Ok(vec![(&1, None)])
        );
    }
}
