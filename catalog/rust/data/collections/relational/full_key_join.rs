//! Full outer join of uniquely keyed inputs.

use crate::unique_key_index::{DuplicatePosition, unique_key_index};

/// A matched or unmatched pair of records.
pub type JoinedPair<'a, L, R> = (Option<&'a L>, Option<&'a R>);
/// Identifies the source of an ambiguous key.
#[derive(Debug, PartialEq, Eq)]
pub enum FullJoinError {
    /// Left table repeats a key.
    Left(DuplicatePosition),
    /// Right table repeats a key.
    Right(DuplicatePosition),
}

/// Aligns records by key, including rows missing from either input.
///
/// # Errors
/// Reports duplicate keys in either input, checking the left table first.
pub fn full_key_join<'a, L, R, K: Ord>(
    left: &'a [L],
    right: &'a [R],
    left_key: impl FnMut(&L) -> K,
    right_key: impl FnMut(&R) -> K,
) -> Result<Vec<JoinedPair<'a, L, R>>, FullJoinError> {
    let left_index = unique_key_index(left, left_key).map_err(FullJoinError::Left)?;
    let mut right_index = unique_key_index(right, right_key).map_err(FullJoinError::Right)?;
    let mut rows = std::collections::BTreeMap::new();
    for (key, position) in left_index {
        let reference = right_index.remove(&key).and_then(|index| right.get(index));
        rows.insert(key, (left.get(position), reference));
    }
    for (key, position) in right_index {
        rows.insert(key, (None, right.get(position)));
    }
    Ok(rows.into_values().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_matches_and_unmatched_in_key_order() {
        assert_eq!(
            full_key_join(&[3, 1], &[3, 2], |r| *r, |r| *r),
            Ok(vec![
                (Some(&1), None),
                (None, Some(&2)),
                (Some(&3), Some(&3))
            ])
        );
    }

    #[test]
    fn identifies_side_of_duplicate() {
        let duplicate = DuplicatePosition {
            first: 0,
            repeated: 1,
        };
        assert_eq!(
            full_key_join(&[1], &[2, 2], |r| *r, |r| *r),
            Err(FullJoinError::Right(duplicate))
        );
        assert!(matches!(
            full_key_join(&[1, 1], &[], |r| *r, |r: &u8| *r),
            Err(FullJoinError::Left(_))
        ));
    }

    #[test]
    fn joins_empty_tables() {
        assert_eq!(
            full_key_join(&[] as &[u8], &[], |r| *r, |r: &u8| *r),
            Ok(vec![])
        );
    }
}
