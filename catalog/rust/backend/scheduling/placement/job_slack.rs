//! Estimate waiting slack without overflowing an absolute timestamp.

/// Returns the maximum wait in ticks, or `None` when completion is already infeasible.
#[must_use]
pub fn job_slack(now: u64, deadline: u64, duration: u64) -> Option<u64> {
    deadline.checked_sub(now)?.checked_sub(duration)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn leaves_waiting_time_after_execution() {
        assert_eq!(job_slack(10, 30, 8), Some(12));
    }
    #[test]
    fn permits_completion_exactly_at_deadline() {
        assert_eq!(job_slack(u64::MAX, u64::MAX, 0), Some(0));
        assert_eq!(job_slack(0, u64::MAX, u64::MAX), Some(0));
    }
    #[test]
    fn rejects_already_late_or_impossible_jobs() {
        assert_eq!(job_slack(10, 9, 0), None);
        assert_eq!(job_slack(10, 20, 11), None);
    }
}
