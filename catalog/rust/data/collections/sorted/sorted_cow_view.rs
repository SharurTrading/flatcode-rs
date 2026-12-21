//! Borrow an already sorted sequence or return an intentionally owned stable sorted snapshot when reordering is needed.

use std::borrow::Cow;

/// Failure preparing a stable sorted view.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortViewError {
    /// Source count exceeds caller limit.
    Budget,
    /// Temporary order or output allocation failed.
    Capacity,
}

/// Prepare a sorted snapshot, borrowing the original data when possible.
///
/// # Errors
/// Reports exceeded order-work budget or allocation failure.
pub fn sorted_cow_view<T: Ord + Clone>(
    values: &[T],
    max_items: usize,
) -> Result<Cow<'_, [T]>, SortViewError> {
    if values.len() > max_items {
        return Err(SortViewError::Budget);
    }
    if values.is_sorted() {
        return Ok(Cow::Borrowed(values));
    }
    let mut order = Vec::new();
    order
        .try_reserve_exact(values.len())
        .map_err(|_| SortViewError::Capacity)?;
    order.extend(0..values.len());
    order.sort_unstable_by(|&a, &b| values[a].cmp(&values[b]).then(a.cmp(&b)));
    let mut snapshot = Vec::new();
    snapshot
        .try_reserve_exact(values.len())
        .map_err(|_| SortViewError::Capacity)?;
    snapshot.extend(order.into_iter().map(|index| values[index].clone()));
    Ok(Cow::Owned(snapshot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn already_sorted_input_is_borrowed_without_copying() {
        let source = [String::from("a"), String::from("b")];
        let view = sorted_cow_view(&source, 2).expect("bounded");
        let Cow::Borrowed(values) = view else {
            panic!("must borrow")
        };
        assert!(std::ptr::eq(values, std::ptr::from_ref(&source[..])));
    }

    #[test]
    fn unsorted_input_produces_owned_stable_snapshot() {
        #[derive(Clone, Debug)]
        struct Item {
            key: u8,
            label: &'static str,
        }
        impl PartialEq for Item {
            fn eq(&self, other: &Self) -> bool {
                self.key == other.key
            }
        }
        impl Eq for Item {}
        impl PartialOrd for Item {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }
        impl Ord for Item {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                self.key.cmp(&other.key)
            }
        }
        let source = [
            Item { key: 2, label: "a" },
            Item { key: 1, label: "b" },
            Item { key: 2, label: "c" },
        ];
        let view = sorted_cow_view(&source, 3).expect("bounded");
        let Cow::Owned(values) = view else {
            panic!("must own sorted snapshot")
        };
        assert_eq!(
            values.iter().map(|item| item.label).collect::<Vec<_>>(),
            ["b", "a", "c"]
        );
        assert_eq!(
            source.iter().map(|item| item.label).collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
    }

    #[test]
    fn checks_budget_before_scanning_or_allocating() {
        let source = [(); usize::MAX];
        assert_eq!(sorted_cow_view(&source, 8), Err(SortViewError::Budget));
    }
}
