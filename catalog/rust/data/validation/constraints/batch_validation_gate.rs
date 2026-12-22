//! All-or-nothing batch validation gate returning rejected items intact.
//!
//! ```rust
//! use app_components::batch_validation_gate::validate_batch_all_or_nothing;
//!
//! let items = vec![(1_u64, "ok"), (2, ""), (1, "dup")];
//! let res = validate_batch_all_or_nothing(
//!     items,
//!     |item| item.0,
//!     |item| (!item.1.is_empty()).then_some(()).ok_or("blank label"),
//! );
//! assert!(matches!(
//!     res,
//!     Err(err) if err.items.len() == 3
//!         && err.rejections == vec![
//!             app_components::batch_validation_gate::BatchRejection::RuleFailed {
//!                 index: 1, error: "blank label"
//!             },
//!             app_components::batch_validation_gate::BatchRejection::DuplicateKey { index: 2, first_index: 0 },
//!         ]
//! ));
//! ```

use std::{
    collections::{BTreeMap, btree_map::Entry},
    error::Error,
    fmt,
};

/// Individual failure recorded against a zero-based batch position.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchRejection<E> {
    /// Record-level validation rule rejected the item at `index`.
    RuleFailed {
        /// Zero-based position in the original batch.
        index: usize,
        /// Caller-defined validation error.
        error: E,
    },
    /// Record key duplicated an earlier item in the same batch.
    DuplicateKey {
        /// Zero-based position of the duplicate item.
        index: usize,
        /// Zero-based position of the first item holding the same key.
        first_index: usize,
    },
}

/// Returned when any item fails validation, preserving the entire original
/// owned batch intact for caller repair or reporting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchGateError<T, E> {
    /// Original owned batch in exact input order.
    pub items: Vec<T>,
    /// All collected record and duplicate-key rejections in position order.
    pub rejections: Vec<BatchRejection<E>>,
}

impl<T, E> fmt::Display for BatchGateError<T, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "batch rejected with {} validation failure(s)",
            self.rejections.len()
        )
    }
}

impl<T: fmt::Debug, E: fmt::Debug> Error for BatchGateError<T, E> {}

/// Validates every item's rule and cross-batch key uniqueness before accepting
/// the batch. On any failure, returns the entire original batch intact alongside
/// every collected diagnostic.
///
/// # Errors
/// Returns [`BatchGateError`] if at least one rule fails or two items share a key.
pub fn validate_batch_all_or_nothing<T, K: Ord, E>(
    items: Vec<T>,
    mut key: impl FnMut(&T) -> K,
    mut check: impl FnMut(&T) -> Result<(), E>,
) -> Result<Vec<T>, BatchGateError<T, E>> {
    let mut seen: BTreeMap<K, usize> = BTreeMap::new();
    let mut rejections = Vec::new();

    for (index, item) in items.iter().enumerate() {
        if let Err(error) = check(item) {
            rejections.push(BatchRejection::RuleFailed { index, error });
        }
        match seen.entry(key(item)) {
            Entry::Occupied(occupied) => rejections.push(BatchRejection::DuplicateKey {
                index,
                first_index: *occupied.get(),
            }),
            Entry::Vacant(vacant) => {
                vacant.insert(index);
            }
        }
    }

    if rejections.is_empty() {
        Ok(items)
    } else {
        Err(BatchGateError { items, rejections })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_unique_batch_in_input_order() {
        let items = vec![(10, "a"), (20, "b"), (30, "c")];
        assert_eq!(
            validate_batch_all_or_nothing(items.clone(), |x| x.0, |_| Ok::<(), &str>(())),
            Ok(items)
        );
        assert_eq!(
            validate_batch_all_or_nothing(
                Vec::<(u64, &str)>::new(),
                |x| x.0,
                |_| Ok::<(), &str>(())
            ),
            Ok(vec![])
        );
    }

    #[test]
    fn collects_every_rule_and_duplicate_failure_and_returns_owned_batch_intact() {
        let items = vec![
            (1, String::from("ok")),
            (2, String::new()),
            (1, String::new()),
        ];
        let err = validate_batch_all_or_nothing(
            items.clone(),
            |x| x.0,
            |x| (!x.1.is_empty()).then_some(()).ok_or("empty"),
        )
        .unwrap_err();
        assert_eq!(err.items, items);
        assert_eq!(
            err.to_string(),
            "batch rejected with 3 validation failure(s)"
        );
        assert_eq!(
            err.rejections,
            vec![
                BatchRejection::RuleFailed {
                    index: 1,
                    error: "empty"
                },
                BatchRejection::RuleFailed {
                    index: 2,
                    error: "empty"
                },
                BatchRejection::DuplicateKey {
                    index: 2,
                    first_index: 0
                },
            ]
        );
    }
}
