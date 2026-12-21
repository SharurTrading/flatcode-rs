//! Find the smallest feasible integer in an inclusive bounded interval using a fallible monotone predicate.

/// Invalid search interval or caller predicate failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FeasibilityError<E> {
    /// The lower bound exceeds the upper bound.
    InvertedInterval,
    /// The caller predicate returned an error.
    Predicate(E),
}

/// Find the smallest feasible integer in an inclusive bounded interval using a fallible monotone predicate.
///
/// Feasibility must transition at most once from false to true; no feasible value produces `Ok(None)`.
///
/// # Errors
/// Reports inverted interval bounds or a caller-supplied error during feasibility evaluation.
pub fn first_feasible_integer<E>(
    lower: u64,
    upper: u64,
    mut feasible: impl FnMut(u64) -> Result<bool, E>,
) -> Result<Option<u64>, FeasibilityError<E>> {
    if lower > upper {
        return Err(FeasibilityError::InvertedInterval);
    }
    if !feasible(upper).map_err(FeasibilityError::Predicate)? {
        return Ok(None);
    }
    let (mut low, mut high) = (lower, upper);
    while low < high {
        let middle = u64::midpoint(low, high);
        if feasible(middle).map_err(FeasibilityError::Predicate)? {
            high = middle;
        } else {
            low = middle.saturating_add(1);
        }
    }
    Ok(Some(low))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_inverted_interval_before_predicate_evaluation() {
        let mut called = false;
        assert_eq!(
            first_feasible_integer(5, 4, |_| {
                called = true;
                Ok::<_, ()>(false)
            }),
            Err(FeasibilityError::InvertedInterval)
        );
        assert!(!called);
    }

    #[test]
    fn finds_boundary_including_maximum_integer() {
        assert_eq!(
            first_feasible_integer(0, u64::MAX, |value| Ok::<_, ()>(value >= u64::MAX - 2)),
            Ok(Some(u64::MAX - 2))
        );
    }

    #[test]
    fn reports_absent_feasible_point() {
        assert_eq!(
            first_feasible_integer(1, 10, |_| Ok::<_, ()>(false)),
            Ok(None)
        );
    }

    #[test]
    fn propagates_predicate_error() {
        assert_eq!(
            first_feasible_integer(1, 10, |_| Err::<bool, _>("failed")),
            Err(FeasibilityError::Predicate("failed"))
        );
    }
}
