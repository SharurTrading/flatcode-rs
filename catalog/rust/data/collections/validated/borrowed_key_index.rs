//! Retain a validated borrowed row index with stable ordering within repeated keys.

/// Failure to construct a borrowed row index.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexError {
    /// Row count is above the caller's index budget.
    Budget,
    /// Index storage cannot be allocated.
    Capacity,
}

/// Unique lookup matched more than one source row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AmbiguousKey {
    /// Number of rows sharing the key.
    pub matches: usize,
}

/// Borrowed keyed row index, using a compact sorted vector of keys and source positions.
///
/// Index keys and the source state used to project them must retain stable ordering and identity.
pub struct BorrowedKeyIndex<'a, K, T> {
    rows: &'a [T],
    positions: Vec<(K, usize)>,
}

impl<'a, K: Ord, T> BorrowedKeyIndex<'a, K, T> {
    /// Build an index within a caller-supplied row budget.
    ///
    /// # Errors
    /// Reports a row budget violation or inability to reserve index storage.
    pub fn new(
        rows: &'a [T],
        max_rows: usize,
        mut key: impl FnMut(&T) -> K,
    ) -> Result<Self, IndexError> {
        if rows.len() > max_rows {
            return Err(IndexError::Budget);
        }
        let mut positions = Vec::new();
        positions
            .try_reserve_exact(rows.len())
            .map_err(|_| IndexError::Capacity)?;
        positions.extend(
            rows.iter()
                .enumerate()
                .map(|(index, row)| (key(row), index)),
        );
        positions.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        Ok(Self { rows, positions })
    }

    fn bounds(&self, key: &K) -> std::ops::Range<usize> {
        let first = self.positions.partition_point(|(stored, _)| stored < key);
        let end = self.positions.partition_point(|(stored, _)| stored <= key);
        first..end
    }

    /// Iterate borrowed matching rows in original input order.
    pub fn rows(&self, key: &K) -> impl Iterator<Item = &'a T> + '_ {
        self.positions[self.bounds(key)]
            .iter()
            .map(|(_, index)| &self.rows[*index])
    }

    /// Borrow the only row for a key, if any.
    ///
    /// # Errors
    /// Reports the number of matching rows when a key is ambiguous.
    pub fn unique(&self, key: &K) -> Result<Option<&'a T>, AmbiguousKey> {
        let range = self.bounds(key);
        if range.len() > 1 {
            return Err(AmbiguousKey {
                matches: range.len(),
            });
        }
        Ok(self
            .positions
            .get(range)
            .and_then(|matches| matches.first())
            .map(|(_, index)| &self.rows[*index]))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn projects_each_key_once_and_retains_original_order_within_duplicates() {
        let rows = [(2, "third"), (1, "first"), (2, "fourth")];
        let mut calls = 0;
        let index = BorrowedKeyIndex::new(&rows, 3, |row| {
            calls += 1;
            row.0
        })
        .expect("valid");
        assert_eq!(calls, 3);
        let matching = index.rows(&2).collect::<Vec<_>>();
        assert_eq!(matching, [&rows[0], &rows[2]]);
        assert!(std::ptr::eq(matching[0], std::ptr::from_ref(&rows[0])));
    }

    #[test]
    fn distinguishes_missing_unique_and_ambiguous_keys() {
        let rows = [(1, "a"), (1, "b"), (2, "c")];
        let index = BorrowedKeyIndex::new(&rows, 3, |row| row.0).expect("valid");
        assert_eq!(index.unique(&9), Ok(None));
        assert_eq!(index.unique(&2), Ok(Some(&rows[2])));
        assert_eq!(index.unique(&1), Err(AmbiguousKey { matches: 2 }));
    }

    #[test]
    fn checks_budget_and_capacity_before_key_projection() {
        let data = [(); usize::MAX];
        assert!(matches!(
            BorrowedKeyIndex::new(&data, 4, |()| -> u8 { panic!("over budget") }),
            Err(IndexError::Budget)
        ));
        assert!(matches!(
            BorrowedKeyIndex::new(&data, usize::MAX, |()| 0_u8),
            Err(IndexError::Capacity)
        ));
    }
}
