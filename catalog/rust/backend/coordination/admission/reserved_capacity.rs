//! Preserve a fixed capacity reserve for privileged jobs.
/// Returns admission decision. Ordinary work must remain within total minus
/// reserved units; privileged work may use total units. Returns `None` for
/// inconsistent capacity metadata.
#[must_use]
pub fn reserved_capacity(
    total: u64,
    reserved: u64,
    used: u64,
    requested: u64,
    privileged: bool,
) -> Option<bool> {
    let ordinary = total.checked_sub(reserved)?;
    if used > total {
        return None;
    }
    let limit = if privileged { total } else { ordinary };
    Some(
        requested == 0
            || limit
                .checked_sub(used)
                .is_some_and(|remaining| requested <= remaining),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_work_cannot_consume_capacity_reserved_for_urgent_work() {
        assert_eq!(reserved_capacity(10, 3, 6, 2, false), Some(false));
        assert_eq!(reserved_capacity(10, 3, 6, 2, true), Some(true));
    }
    #[test]
    fn admits_exact_limit_and_zero_request() {
        assert_eq!(reserved_capacity(10, 3, 6, 1, false), Some(true));
        assert_eq!(
            reserved_capacity(u64::MAX, 1, u64::MAX, 0, false),
            Some(true)
        );
    }
    #[test]
    fn rejects_bad_metadata_and_overcommit() {
        assert_eq!(reserved_capacity(3, 4, 0, 1, true), None);
        assert_eq!(reserved_capacity(3, 1, 4, 0, true), None);
        assert_eq!(
            reserved_capacity(u64::MAX, 0, u64::MAX, 1, true),
            Some(false)
        );
    }
}
