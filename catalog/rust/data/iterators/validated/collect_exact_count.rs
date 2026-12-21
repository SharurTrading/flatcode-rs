//! Collect exactly the promised number of iterator items while detecting both short and long input.

use std::collections::TryReserveError;

/// Failure to collect the declared exact number of items.
pub enum ExactCountError<I: Iterator> {
    /// Requested count exceeds configured collection maximum; source is untouched.
    Budget(I),
    /// Allocation failure before source consumption.
    Capacity {
        /// Unconsumed original source.
        source: I,
        /// Reservation failure.
        cause: TryReserveError,
    },
    /// Source ended before the expected count.
    Short {
        /// All collected input values.
        values: Vec<I::Item>,
        /// Required count.
        expected: usize,
        /// Original iterator positioned after its first end marker.
        remaining: I,
    },
    /// Source yielded an extra item after the expected count.
    Long {
        /// First expected values.
        values: Vec<I::Item>,
        /// First extra original item.
        extra: I::Item,
        /// Unconsumed tail after the extra item.
        remaining: I,
    },
}

impl<I: Iterator> std::fmt::Debug for ExactCountError<I>
where
    I::Item: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Budget(_) => f.debug_struct("Budget").finish_non_exhaustive(),
            Self::Capacity { cause, .. } => f
                .debug_struct("Capacity")
                .field("cause", cause)
                .finish_non_exhaustive(),
            Self::Short {
                values, expected, ..
            } => f
                .debug_struct("Short")
                .field("values", values)
                .field("expected", expected)
                .finish_non_exhaustive(),
            Self::Long { values, extra, .. } => f
                .debug_struct("Long")
                .field("values", values)
                .field("extra", extra)
                .finish_non_exhaustive(),
        }
    }
}

/// Collect an exact item count, retaining owned data on mismatch.
///
/// # Errors
/// Returns budget, storage, short-input or long-input failure with recoverable source data.
pub fn collect_exact_count<I: Iterator>(
    mut source: I,
    expected: usize,
    max_count: usize,
) -> Result<Vec<I::Item>, ExactCountError<I>> {
    if expected > max_count {
        return Err(ExactCountError::Budget(source));
    }
    let mut values = Vec::new();
    if let Err(cause) = values.try_reserve_exact(expected) {
        return Err(ExactCountError::Capacity { source, cause });
    }
    for _ in 0..expected {
        match source.next() {
            Some(value) => values.push(value),
            None => {
                return Err(ExactCountError::Short {
                    values,
                    expected,
                    remaining: source,
                });
            }
        }
    }
    match source.next() {
        Some(extra) => Err(ExactCountError::Long {
            values,
            extra,
            remaining: source,
        }),
        None => Ok(values),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_exact_expected_sequence() {
        let result = collect_exact_count([String::from("a"), String::from("b")].into_iter(), 2, 2);
        assert!(matches!(result,Ok(values) if values==["a","b"]));
    }

    #[test]
    fn long_input_recovers_extra_and_remaining_values() {
        let source = [String::from("a"), String::from("b"), String::from("c")].into_iter();
        let Err(ExactCountError::Long {
            values,
            extra,
            remaining,
        }) = collect_exact_count(source, 1, 1)
        else {
            panic!("long")
        };
        assert_eq!(values, ["a"]);
        assert_eq!(extra, "b");
        assert_eq!(remaining.collect::<Vec<_>>(), ["c"]);
    }

    #[test]
    fn distinguishes_budget_and_short_input() {
        let Err(ExactCountError::Budget(source)) = collect_exact_count([1, 2].into_iter(), 3, 2)
        else {
            panic!("budget")
        };
        assert_eq!(source.collect::<Vec<_>>(), [1, 2]);
        let Err(ExactCountError::Short {
            values, expected, ..
        }) = collect_exact_count([1, 2].into_iter(), 3, 3)
        else {
            panic!("short")
        };
        assert_eq!(values, [1, 2]);
        assert_eq!(expected, 3);
    }
}
