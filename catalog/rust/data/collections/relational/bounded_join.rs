//! Many-to-many inner join with an output cardinality limit.

use std::collections::BTreeMap;

/// The join would exceed its maximum output size.
#[derive(Debug, PartialEq, Eq)]
pub struct JoinLimit;

/// Returns pairs in left input order and then right input order.
///
/// # Errors
/// Returns `JoinLimit` when any additional pair would exceed the limit.
pub fn bounded_join<'a, L, R, K: Ord>(
    left: &'a [L],
    right: &'a [R],
    mut left_key: impl FnMut(&L) -> K,
    mut right_key: impl FnMut(&R) -> K,
    max_rows: usize,
) -> Result<Vec<(&'a L, &'a R)>, JoinLimit> {
    let mut index = BTreeMap::<K, Vec<&R>>::new();
    for row in right {
        index.entry(right_key(row)).or_default().push(row);
    }
    let mut matches = Vec::new();
    for row in left {
        if let Some(references) = index.get(&left_key(row)) {
            if references.len() > max_rows.saturating_sub(matches.len()) {
                return Err(JoinLimit);
            }
            matches.extend(references.iter().map(|reference| (row, *reference)));
        }
    }
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_matches_in_source_order() {
        let left = [(1, "a"), (2, "b"), (3, "a")];
        let right = [("a", 9), ("a", 7)];
        assert_eq!(
            bounded_join(&left, &right, |r| r.1, |r| r.0, 4),
            Ok(vec![
                (&left[0], &right[0]),
                (&left[0], &right[1]),
                (&left[2], &right[0]),
                (&left[2], &right[1])
            ])
        );
    }

    #[test]
    fn rejects_result_above_limit() {
        assert_eq!(
            bounded_join(&[1, 1], &[1, 1], |r| *r, |r| *r, 3),
            Err(JoinLimit)
        );
    }

    #[test]
    fn permits_zero_limit_when_no_match() {
        assert_eq!(bounded_join(&[1], &[2], |r| *r, |r| *r, 0), Ok(vec![]));
    }
}
