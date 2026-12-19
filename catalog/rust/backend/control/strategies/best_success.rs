//! Evaluate alternative candidates with stable tie-breaking and retained failures.

/// Selection of the highest-ranked successful alternative.
#[derive(Debug, PartialEq, Eq)]
pub struct BestSuccess<T, S, E> {
    /// Index of the selected strategy in the input sequence.
    pub index: usize,
    /// Selected output.
    pub value: T,
    /// Selected output's rank.
    pub score: S,
    /// Errors and their original strategy indices, in input order.
    pub failures: Vec<(usize, E)>,
}

/// Invokes every strategy once and selects the success with greatest score.
///
/// Equal scores retain the earliest success. The caller chooses the score
/// ordering and ensures all strategies can run independently, since even
/// strategies whose output is not selected are executed.
///
/// # Errors
/// Returns every error with its zero-based strategy index if no strategy
/// succeeds. An empty input returns an empty error vector.
///
/// # Panics
/// Propagates panics from caller-provided strategies, scores or comparisons.
pub fn best_success<I: ?Sized, T, S: Ord, E>(
    input: &I,
    strategies: impl IntoIterator<Item = impl FnMut(&I) -> Result<T, E>>,
    mut score: impl FnMut(&T) -> S,
) -> Result<BestSuccess<T, S, E>, Vec<(usize, E)>> {
    let mut failures = Vec::new();
    let mut best: Option<(usize, T, S)> = None;
    for (index, mut strategy) in strategies.into_iter().enumerate() {
        match strategy(input) {
            Err(error) => failures.push((index, error)),
            Ok(value) => {
                let rank = score(&value);
                if best
                    .as_ref()
                    .is_none_or(|(_, _, previous)| rank > *previous)
                {
                    best = Some((index, value, rank));
                }
            }
        }
    }
    match best {
        Some((index, value, rank)) => Ok(BestSuccess {
            index,
            value,
            score: rank,
            failures,
        }),
        None => Err(failures),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_highest_scored_candidate_and_records_failures_with_indices() {
        type Estimate = fn(&str) -> Result<usize, &'static str>;
        let strategies: [Estimate; 4] = [
            |name| Ok(name.len()),
            |_| Err("unavailable"),
            |_| Ok(20),
            |_| Err("invalid"),
        ];

        assert_eq!(
            best_success("report", strategies, |size| *size),
            Ok(BestSuccess {
                index: 2,
                value: 20,
                score: 20,
                failures: vec![(1, "unavailable"), (3, "invalid")],
            })
        );
    }

    #[test]
    fn tied_candidates_keep_the_first_and_every_success_is_scored_once() {
        type Candidate = fn(&()) -> Result<&'static str, ()>;
        let strategies: [Candidate; 3] = [|()| Ok("first"), |()| Ok("other"), |()| Ok("tiny")];
        let mut scored = Vec::new();
        let selection = best_success(&(), strategies, |name| {
            scored.push(*name);
            name.len()
        });

        assert_eq!(scored, ["first", "other", "tiny"]);
        assert_eq!(
            selection,
            Ok(BestSuccess {
                index: 0,
                value: "first",
                score: 5,
                failures: vec![],
            })
        );
    }

    #[test]
    fn all_failed_candidates_preserve_every_error_and_never_get_scored() {
        type Candidate = fn(&()) -> Result<(), &'static str>;
        let strategies: [Candidate; 2] = [|()| Err("offline"), |()| Err("missing")];
        let mut scored = Vec::new();
        let selection = best_success(&(), strategies, |()| scored.push("scored"));

        assert_eq!(selection, Err(vec![(0, "offline"), (1, "missing")]));
        assert_eq!(scored, Vec::<&str>::new());
    }

    #[test]
    fn empty_strategy_list_returns_no_candidate() {
        let strategies = std::iter::empty::<fn(&()) -> Result<(), ()>>();
        assert_eq!(best_success(&(), strategies, |()| 0), Err(vec![]));
    }
}
