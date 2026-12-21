//! Sequence jobs that must pass through the same two machines in the same order to minimize makespan.

/// Sequence jobs that must pass through the same two machines in the same order to minimize makespan.
///
/// Each job supplies processing durations on the first and second machine; all jobs are available initially; ties are deterministic.
#[must_use]
pub fn two_machine_johnson_order(jobs: &[(u64, u64)]) -> Vec<usize> {
    let (mut early, mut late): (Vec<_>, Vec<_>) =
        (0..jobs.len()).partition(|&index| jobs[index].0 <= jobs[index].1);
    early.sort_unstable_by_key(|&index| (jobs[index].0, index));
    late.sort_unstable_by_key(|&index| (std::cmp::Reverse(jobs[index].1), index));
    early.extend(late);
    early
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn places_first_machine_short_jobs_early_and_second_machine_short_jobs_late() {
        assert_eq!(
            two_machine_johnson_order(&[(6, 2), (1, 4), (3, 5), (5, 1)]),
            vec![1, 2, 0, 3]
        );
    }

    #[test]
    fn preserves_input_order_on_equal_durations() {
        assert_eq!(two_machine_johnson_order(&[(2, 2), (2, 2)]), vec![0, 1]);
    }
}
