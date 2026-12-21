//! Shift a signed epoch-second value by a fixed offset in minutes.

/// Shift a signed epoch-second value by a fixed offset in minutes.
///
/// Offset must lie between negative and positive 23:59; returns None on overflow.
#[must_use]
pub fn utc_offset_epoch_seconds(seconds: i64, offset_minutes: i32) -> Option<i64> {
    if !(-1439..=1439).contains(&offset_minutes) {
        return None;
    }
    seconds.checked_add(i64::from(offset_minutes).checked_mul(60)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_signed_minute_offset() {
        assert_eq!(utc_offset_epoch_seconds(1200, -30), Some(-600));
    }

    #[test]
    fn rejects_invalid_and_overflowing_offset() {
        assert_eq!(
            [
                utc_offset_epoch_seconds(0, 1440),
                utc_offset_epoch_seconds(i64::MAX, 1)
            ],
            [None, None]
        );
    }
}
