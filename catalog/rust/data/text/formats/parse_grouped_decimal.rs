//! Parse a signed decimal integer with optional strict three-digit grouping.

/// Parse a signed decimal integer with optional strict three-digit grouping.
///
/// Leading minus is accepted, plus is rejected; a separator may not be a digit or sign; grouped fields after the first have exactly three ASCII digits.
#[must_use]
pub fn parse_grouped_decimal(text: &str, separator: char) -> Option<i64> {
    if separator.is_ascii_digit() || matches!(separator, '+' | '-') {
        return None;
    }
    let (negative, body) = text
        .strip_prefix('-')
        .map_or((false, text), |body| (true, body));
    let mut groups = body.split(separator).peekable();
    let first = groups.next()?;
    if first.is_empty()
        || !first.bytes().all(|byte| byte.is_ascii_digit())
        || (groups.peek().is_some() && first.len() > 3)
    {
        return None;
    }
    let mut magnitude = first.parse::<u64>().ok()?;
    for group in groups {
        if group.len() != 3 || !group.bytes().all(|byte| byte.is_ascii_digit()) {
            return None;
        }
        magnitude = magnitude
            .checked_mul(1000)?
            .checked_add(group.parse::<u64>().ok()?)?;
    }
    let value = i128::from(magnitude);
    i64::try_from(if negative {
        value.checked_neg()?
    } else {
        value
    })
    .ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_minimum_signed_value_and_grouped_counts() {
        assert_eq!(
            [
                parse_grouped_decimal("-9,223,372,036,854,775,808", ','),
                parse_grouped_decimal("12,345", ',')
            ],
            [Some(i64::MIN), Some(12_345)]
        );
    }

    #[test]
    fn rejects_bad_group_width_and_excess_magnitude() {
        assert_eq!(
            [
                parse_grouped_decimal("1,23", ','),
                parse_grouped_decimal("9,223,372,036,854,775,808", ',')
            ],
            [None, None]
        );
    }
}
