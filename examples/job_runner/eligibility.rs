//! Business rule for the job scheduler.

/// Determines eligibility using the scheduled instant and current time in milliseconds.
pub fn is_due(scheduled_at: u64, now: u64) -> bool {
    now >= scheduled_at
}
