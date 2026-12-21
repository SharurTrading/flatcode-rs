//! Find the smallest positive integer not present in a set of observations.

/// Find the smallest positive integer not present in a set of observations.
///
/// Zero and duplicate values do not occupy positive identifiers.
#[must_use]
pub fn smallest_missing_positive(values: &[u64]) -> Option<u64> {
    let present: std::collections::BTreeSet<_> = values.iter().copied().collect();
    let mut next = 1_u64;
    for value in present {
        if value < next {
            continue;
        }
        if value > next {
            break;
        }
        next = next.checked_add(1)?;
    }
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_duplicates_and_zero() {
        assert_eq!(smallest_missing_positive(&[0, 1, 1, 3, 4]), Some(2));
    }

    #[test]
    fn handles_absent_first_value() {
        assert_eq!(smallest_missing_positive(&[u64::MAX]), Some(1));
    }
}
