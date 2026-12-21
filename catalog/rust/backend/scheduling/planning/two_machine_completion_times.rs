//! Calculate completion times for a supplied two-machine flow-shop order.

/// Calculate completion times for a supplied two-machine flow-shop order.
///
/// Every job passes through machine one followed by machine two; order must be a complete permutation; both machines start at tick zero.
#[must_use]
pub fn two_machine_completion_times(
    jobs: &[(u64, u64)],
    order: &[usize],
) -> Option<Vec<(u64, u64)>> {
    if jobs.len() != order.len() || crate::inverse_permutation::inverse_permutation(order).is_none()
    {
        return None;
    }
    let (mut first, mut second) = (0_u64, 0_u64);
    let mut completions = Vec::with_capacity(jobs.len());
    for &index in order {
        let (a, b) = jobs[index];
        first = first.checked_add(a)?;
        second = second.max(first).checked_add(b)?;
        completions.push((first, second));
    }
    Some(completions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waits_for_first_stage_and_second_machine_availability() {
        assert_eq!(
            two_machine_completion_times(&[(2, 5), (3, 1), (3, 2)], &[0, 1, 2]),
            Some(vec![(2, 7), (5, 8), (8, 10)])
        );
    }

    #[test]
    fn rejects_invalid_order_and_overflow() {
        assert_eq!(
            [
                two_machine_completion_times(&[(1, 2), (3, 4)], &[0, 0]),
                two_machine_completion_times(&[(u64::MAX, 1)], &[0])
            ],
            [None, None]
        );
    }
}
