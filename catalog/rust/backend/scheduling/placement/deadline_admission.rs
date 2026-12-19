//! Admission for nonpreemptive jobs that are all ready now.
use crate::job_slack::job_slack;

/// Plans a feasible order of job indexes, or returns `None` when a deadline
/// cannot be met. Jobs are (deadline tick, duration ticks); ties retain input order.
#[must_use]
pub fn deadline_admission(now: u64, jobs: &[(u64, u64)]) -> Option<Vec<usize>> {
    let mut order: Vec<_> = (0..jobs.len()).collect();
    order.sort_by_key(|&index| jobs.get(index).map(|job| job.0));
    let mut cursor = now;
    for &index in &order {
        let &(deadline, duration) = jobs.get(index)?;
        job_slack(cursor, deadline, duration)?;
        cursor = cursor.checked_add(duration)?;
    }
    Some(order)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reorders_jobs_to_meet_earlier_deadline() {
        assert_eq!(deadline_admission(0, &[(9, 4), (3, 3)]), Some(vec![1, 0]));
    }
    #[test]
    fn accepts_exact_completion_and_preserves_tie_order() {
        assert_eq!(
            deadline_admission(u64::MAX, &[(u64::MAX, 0); 2]),
            Some(vec![0, 1])
        );
        assert_eq!(deadline_admission(0, &[]), Some(vec![]));
    }
    #[test]
    fn rejects_backlog_when_individually_feasible_jobs_overlap() {
        assert_eq!(deadline_admission(0, &[(3, 2), (3, 2)]), None);
    }
}
