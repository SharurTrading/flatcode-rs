//! Expand positive run counts subject to a caller-specified output element limit.

/// Expand positive run counts subject to a caller-specified output element limit.
///
/// Zero-length runs are invalid; allocation failure and excessive total length return None.
#[must_use]
pub fn rle_decode<T: Copy>(runs: &[(T, usize)], limit: usize) -> Option<Vec<T>> {
    let mut count = 0_usize;
    for &(_, run) in runs {
        if run == 0 {
            return None;
        }
        count = count.checked_add(run)?;
        if count > limit {
            return None;
        }
    }
    let mut result = Vec::new();
    result.try_reserve_exact(count).ok()?;
    for &(value, run) in runs {
        result.extend(std::iter::repeat_n(value, run));
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_runs_in_input_order() {
        assert_eq!(rle_decode(&[(2, 3), (9, 1)], 4), Some(vec![2, 2, 2, 9]));
    }

    #[test]
    fn rejects_zero_and_over_budget_runs() {
        assert_eq!(
            [rle_decode(&[(2, 0)], 4), rle_decode(&[(3, 5)], 4)],
            [None, None]
        );
    }
}
