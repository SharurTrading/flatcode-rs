//! Schedule initially available nonpreemptive jobs in ascending deadline order and report missed deadlines.

/// Schedule initially available nonpreemptive jobs in ascending deadline order and report missed deadlines.
///
/// Each job is `(duration, absolute_deadline)`; equal deadlines preserve input order; completion equal to deadline is accepted.
#[must_use]
pub fn earliest_deadline_schedule(
    jobs: &[(u64, u64)],
    origin: u64,
) -> Option<(Vec<usize>, Vec<usize>)> {
    let mut order: Vec<_> = (0..jobs.len()).collect();
    order.sort_unstable_by_key(|&index| (jobs[index].1, index));
    let mut time = origin;
    let mut missed = Vec::new();
    for &index in &order {
        let (duration, deadline) = jobs[index];
        time = time.checked_add(duration)?;
        if time > deadline {
            missed.push(index);
        }
    }
    Some((order, missed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_deadlines_and_reports_lateness() {
        assert_eq!(
            earliest_deadline_schedule(&[(4, 8), (3, 3), (2, 8)], 0),
            Some((vec![1, 0, 2], vec![2]))
        );
    }

    #[test]
    fn rejects_overflowed_completion_times() {
        assert_eq!(
            earliest_deadline_schedule(&[(2, u64::MAX)], u64::MAX - 1),
            None
        );
    }
}
