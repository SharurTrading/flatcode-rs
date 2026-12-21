//! Parse elapsed time in hours:MM:SS notation without resetting at a day boundary.

/// Parse elapsed time in hours:MM:SS notation without resetting at a day boundary.
///
/// Hours contain one or more ASCII digits; minute and second fields contain exactly two digits in 00..59.
#[must_use]
pub fn parse_elapsed_hms(text: &str) -> Option<u64> {
    let mut parts = text.split(':');
    let hours_text = parts.next()?;
    let minutes_text = parts.next()?;
    let seconds_text = parts.next()?;
    if parts.next().is_some()
        || hours_text.is_empty()
        || minutes_text.len() != 2
        || seconds_text.len() != 2
    {
        return None;
    }
    if ![hours_text, minutes_text, seconds_text]
        .iter()
        .all(|part| part.bytes().all(|byte| byte.is_ascii_digit()))
    {
        return None;
    }
    let hours = hours_text.parse::<u64>().ok()?;
    let minutes = minutes_text.parse::<u64>().ok()?;
    let seconds = seconds_text.parse::<u64>().ok()?;
    if minutes >= 60 || seconds >= 60 {
        return None;
    }
    hours
        .checked_mul(3600)?
        .checked_add(minutes.checked_mul(60)?)?
        .checked_add(seconds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_more_than_twenty_four_hours() {
        assert_eq!(parse_elapsed_hms("49:02:03"), Some(176_523));
    }

    #[test]
    fn rejects_malformed_fields_and_overflow() {
        assert_eq!(
            [
                parse_elapsed_hms("1:2:03"),
                parse_elapsed_hms("18446744073709551615:00:00")
            ],
            [None, None]
        );
    }
}
