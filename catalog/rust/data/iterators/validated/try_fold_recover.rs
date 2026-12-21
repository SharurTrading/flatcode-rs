//! Fold owned iterator input while preserving the accumulator, rejected item and unconsumed source on a recoverable step failure.

/// A failed fold step retaining the state, rejected input and remaining source.
pub struct FoldFailure<A, I: Iterator, E> {
    /// Accumulator supplied back by the failed step.
    pub accumulator: A,
    /// Item supplied back for potential retry.
    pub item: I::Item,
    /// Unconsumed iterator tail.
    pub remaining: I,
    /// Original step failure.
    pub cause: E,
}

impl<A: std::fmt::Debug, I: Iterator, E: std::fmt::Debug> std::fmt::Debug for FoldFailure<A, I, E>
where
    I::Item: std::fmt::Debug,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FoldFailure")
            .field("accumulator", &self.accumulator)
            .field("item", &self.item)
            .field("cause", &self.cause)
            .finish_non_exhaustive()
    }
}

/// Fold input values with explicit recovery of the failed step's state.
///
/// # Errors
/// Returns accumulator, rejected item, remaining iterator and operation error.
pub fn try_fold_recover<A, I: Iterator, E>(
    mut accumulator: A,
    mut source: I,
    mut step: impl FnMut(A, I::Item) -> Result<A, (A, I::Item, E)>,
) -> Result<A, FoldFailure<A, I, E>> {
    while let Some(item) = source.next() {
        match step(accumulator, item) {
            Ok(next) => accumulator = next,
            Err((accumulator, item, cause)) => {
                return Err(FoldFailure {
                    accumulator,
                    item,
                    remaining: source,
                    cause,
                });
            }
        }
    }
    Ok(accumulator)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_accumulator_and_owned_rejected_item() {
        let source = [String::from("a"), String::from("bad"), String::from("c")].into_iter();
        let result = try_fold_recover(String::new(), source, |mut acc, item| {
            if item == "bad" {
                Err((acc, item, "invalid"))
            } else {
                acc.push_str(&item);
                Ok(acc)
            }
        });
        let Err(failure) = result else {
            panic!("expected failure")
        };
        assert_eq!(failure.accumulator, "a");
        assert_eq!(failure.item, "bad");
        assert_eq!(failure.cause, "invalid");
        assert_eq!(failure.remaining.collect::<Vec<_>>(), ["c"]);
    }

    #[test]
    fn successful_fold_returns_final_authoritative_accumulator() {
        let result = try_fold_recover(
            Vec::new(),
            [String::from("a"), String::from("b")].into_iter(),
            |mut acc, item| {
                acc.push(item);
                Ok::<_, (Vec<String>, String, ())>(acc)
            },
        );
        assert!(matches!(result,Ok(values) if values==["a","b"]));
    }
}
