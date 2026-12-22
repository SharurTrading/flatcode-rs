//! Order-preserving anti-join and semi-join over keyed collections.
//!
//! ```rust
//! use app_components::anti_join::anti_join;
//!
//! let orders = [(1, "a"), (2, "b"), (3, "c")];
//! let shipped = [2];
//! let pending = anti_join(&orders, &shipped, |o| o.0, |id| *id);
//! assert_eq!(pending, vec![&(1, "a"), &(3, "c")]);
//! ```

use std::collections::BTreeSet;

/// Returns borrowed elements from `left` whose key does not appear in `right`,
/// preserving exact input order and multiplicity on `left`.
#[must_use]
pub fn anti_join<'a, 'k, L, R, K: Ord>(
    left: &'a [L],
    right: &'k [R],
    mut left_key: impl FnMut(&'k L) -> K,
    mut right_key: impl FnMut(&'k R) -> K,
) -> Vec<&'a L>
where
    'a: 'k,
{
    let excluded: BTreeSet<K> = right.iter().map(&mut right_key).collect();
    left.iter()
        .filter(|row| !excluded.contains(&left_key(row)))
        .collect()
}

/// Returns borrowed elements from `left` whose key appears in `right`,
/// preserving exact input order and multiplicity on `left`.
#[must_use]
pub fn semi_join<'a, 'k, L, R, K: Ord>(
    left: &'a [L],
    right: &'k [R],
    mut left_key: impl FnMut(&'k L) -> K,
    mut right_key: impl FnMut(&'k R) -> K,
) -> Vec<&'a L>
where
    'a: 'k,
{
    let allowed: BTreeSet<K> = right.iter().map(&mut right_key).collect();
    left.iter()
        .filter(|row| allowed.contains(&left_key(row)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_left_order_and_multiplicity_including_borrowed_keys() {
        let left = [("a", 1), ("b", 2), ("a", 3), ("b", 4), ("c", 5)];
        let right = ["b", "b", "z"];
        assert_eq!(
            anti_join(&left, &right, |r| r.0, |k| *k),
            vec![&("a", 1), &("a", 3), &("c", 5)]
        );
        assert_eq!(
            semi_join(&left, &right, |r| r.0, |k| *k),
            vec![&("b", 2), &("b", 4)]
        );
    }

    #[test]
    fn handles_empty_left_and_empty_right_collections() {
        let left = [(1, "a"), (2, "b")];
        let empty_left: [(i32, &str); 0] = [];
        let right = [1];
        let empty_right: [i32; 0] = [];
        assert_eq!(
            anti_join(&empty_left, &right, |r| r.0, |k| *k),
            [] as [&(i32, &str); 0]
        );
        assert_eq!(
            semi_join(&empty_left, &right, |r| r.0, |k| *k),
            [] as [&(i32, &str); 0]
        );
        assert_eq!(
            anti_join(&left, &empty_right, |r| r.0, |k| *k),
            vec![&(1, "a"), &(2, "b")]
        );
        assert_eq!(
            semi_join(&left, &empty_right, |r| r.0, |k| *k),
            [] as [&(i32, &str); 0]
        );
    }
}
