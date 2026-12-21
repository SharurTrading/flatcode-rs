//! Locate the earliest maximum of a discrete unimodal objective on a bounded inclusive range.

/// Locate the earliest maximum of a discrete unimodal objective on a bounded inclusive range.
///
/// Objective must be strictly increasing before its maximum plateau and strictly decreasing after it; caller evaluation must be deterministic.
///
/// # Errors
/// Returns a caller-supplied error from objective evaluation.
pub fn first_unimodal_maximum<E, V: Ord>(
    lower: u64,
    upper: u64,
    mut evaluate: impl FnMut(u64) -> Result<V, E>,
) -> Result<Option<u64>, E> {
    if lower > upper {
        return Ok(None);
    }
    let (mut low, mut high) = (lower, upper);
    while low < high {
        let middle = u64::midpoint(low, high);
        let next = middle.saturating_add(1);
        if evaluate(middle)? < evaluate(next)? {
            low = next;
        } else {
            high = middle;
        }
    }
    Ok(Some(low))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_earliest_maximum_on_top_plateau() {
        assert_eq!(
            first_unimodal_maximum(0, 10, |x| Ok::<_, ()>(
                x.min(5).min(12_u64.saturating_sub(x))
            )),
            Ok(Some(5))
        );
    }

    #[test]
    fn handles_singleton_and_invalid_interval() {
        assert_eq!(
            [
                first_unimodal_maximum(5, 5, |_| Ok::<_, ()>(0)),
                first_unimodal_maximum(5, 4, |_| Ok::<_, ()>(0))
            ],
            [Ok(Some(5)), Ok(None)]
        );
    }
}
