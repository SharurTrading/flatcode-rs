//! Try ordered alternative operations without dropping previous failures.

/// The first successful output and all earlier strategy errors.
#[derive(Debug, PartialEq, Eq)]
pub struct StrategySuccess<T, E> {
    /// Output of the strategy that succeeded.
    pub value: T,
    /// Errors from earlier strategies, in attempt order.
    pub earlier_errors: Vec<E>,
}

/// Invokes alternatives in input order, stopping at the first success.
///
/// The caller must ensure alternatives can safely be tried after earlier
/// failures. No rollback, repetition or recovery is performed.
///
/// # Errors
/// Returns all errors in attempt order when every strategy fails. An empty
/// strategy list returns an empty error vector.
///
/// # Panics
/// Propagates panics from caller-provided strategies or their iterator.
pub fn first_success<I: ?Sized, T, E>(
    input: &I,
    strategies: impl IntoIterator<Item = impl FnMut(&I) -> Result<T, E>>,
) -> Result<StrategySuccess<T, E>, Vec<E>> {
    let mut earlier_errors = Vec::new();
    for mut strategy in strategies {
        match strategy(input) {
            Ok(value) => {
                return Ok(StrategySuccess {
                    value,
                    earlier_errors,
                });
            }
            Err(error) => earlier_errors.push(error),
        }
    }
    Err(earlier_errors)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn fallback_success_preserves_earlier_errors_and_skips_remaining_strategies() {
        type Decoder<'a> = dyn FnMut(&str) -> Result<String, &'static str> + 'a;
        let later_calls = Cell::new(false);
        let mut primary = |_: &str| -> Result<String, &'static str> { Err("offline") };
        let mut secondary =
            |name: &str| -> Result<String, &'static str> { Ok(name.to_uppercase()) };
        let mut unused = |name: &str| -> Result<String, &'static str> {
            later_calls.set(true);
            Ok(name.to_owned())
        };
        let strategies: [&mut Decoder<'_>; 3] = [&mut primary, &mut secondary, &mut unused];

        assert_eq!(
            first_success("report", strategies),
            Ok(StrategySuccess {
                value: String::from("REPORT"),
                earlier_errors: vec!["offline"],
            })
        );
        assert!(!later_calls.get());
    }

    #[test]
    fn all_failures_are_returned_in_attempt_order() {
        let strategies = [
            |_: &str| Err::<String, _>("offline"),
            |_: &str| Err::<String, _>("unsupported"),
        ];
        assert_eq!(
            first_success("report", strategies),
            Err(vec!["offline", "unsupported"])
        );
    }

    #[test]
    fn initial_success_has_no_prior_errors() {
        assert_eq!(
            first_success("report", [|name: &str| Ok::<_, ()>(name.len())]),
            Ok(StrategySuccess {
                value: 6,
                earlier_errors: vec![],
            })
        );
    }

    #[test]
    fn empty_strategy_list_returns_no_success_and_no_errors() {
        let strategies = std::iter::empty::<fn(&str) -> Result<(), ()>>();
        assert_eq!(first_success("report", strategies), Err(vec![]));
    }
}
