//! Split ordered change entries into fixed-size numbered export batches.
//!
//! ```rust
//! use app_components::bounded_change_batches::bounded_change_batches;
//!
//! let entries = ["a", "b", "c"];
//! let batches = bounded_change_batches(&entries, std::num::NonZeroUsize::MIN.saturating_add(1));
//! assert_eq!(
//!     batches,
//!     vec![
//!         app_components::bounded_change_batches::ChangeBatch {
//!             sequence: 0,
//!             is_final: false,
//!             entries: &["a", "b"]
//!         },
//!         app_components::bounded_change_batches::ChangeBatch {
//!             sequence: 1,
//!             is_final: true,
//!             entries: &["c"]
//!         },
//!     ]
//! );
//! ```

use std::num::NonZeroUsize;

/// One numbered slice of an ordered export sequence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangeBatch<'a, T> {
    /// Zero-based sequence index of this batch.
    pub sequence: usize,
    /// `true` only on the last emitted batch.
    pub is_final: bool,
    /// Ordered entries contained in this batch.
    pub entries: &'a [T],
}

/// Splits `entries` into contiguous batches of up to `batch_size` elements.
///
/// Input order is preserved without copying elements. Empty input yields an empty vector.
#[must_use]
pub fn bounded_change_batches<T>(
    entries: &[T],
    batch_size: NonZeroUsize,
) -> Vec<ChangeBatch<'_, T>> {
    if entries.is_empty() {
        return Vec::new();
    }
    let chunks = entries.chunks(batch_size.get());
    let total = chunks.len();
    chunks
        .enumerate()
        .map(|(sequence, slice)| ChangeBatch {
            sequence,
            is_final: sequence.checked_add(1) == Some(total),
            entries: slice,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_exact_and_partial_final_batches() {
        let size = NonZeroUsize::new(2).expect("positive batch size");
        let exact = bounded_change_batches(&[1, 2, 3, 4], size);
        assert_eq!(
            exact,
            [
                ChangeBatch {
                    sequence: 0,
                    is_final: false,
                    entries: &[1, 2],
                },
                ChangeBatch {
                    sequence: 1,
                    is_final: true,
                    entries: &[3, 4],
                },
            ]
        );
        let partial = bounded_change_batches(&[1, 2, 3], size);
        assert_eq!(partial.len(), 2);
        assert!(!partial[0].is_final);
        assert!(partial[1].is_final);
        assert_eq!(partial[1].entries, [3]);
    }

    #[test]
    fn handles_empty_and_single_batch_inputs() {
        let size = NonZeroUsize::new(5).expect("positive batch size");
        assert_eq!(bounded_change_batches(&[] as &[u32], size), []);
        assert_eq!(
            bounded_change_batches(&["only"], size),
            [ChangeBatch {
                sequence: 0,
                is_final: true,
                entries: &["only"],
            }]
        );
    }

    #[test]
    fn preserves_input_order_with_unit_batch_size() {
        let batches = bounded_change_batches(&["k1", "k2", "k3"], NonZeroUsize::MIN);
        assert_eq!(
            batches,
            [
                ChangeBatch {
                    sequence: 0,
                    is_final: false,
                    entries: &["k1"],
                },
                ChangeBatch {
                    sequence: 1,
                    is_final: false,
                    entries: &["k2"],
                },
                ChangeBatch {
                    sequence: 2,
                    is_final: true,
                    entries: &["k3"],
                },
            ]
        );
    }
}
