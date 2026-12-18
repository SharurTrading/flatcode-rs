//! Exact fixed-scale decimal parsing and formatting without floating point.

/// Decimal conversion failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecimalError {
    /// Scale exceeds the supported range (0 through 38).
    Scale,
    /// Input was not a signed or unsigned decimal with an integer part.
    Syntax,
    /// Input has more fractional digits than requested.
    Precision,
    /// Scaled integer is not representable.
    Overflow,
}

/// Parses digits with optional sign and fractional part into a scaled integer.
/// Short fractional parts are right-padded; excess precision is rejected.
///
/// # Errors
///
/// Reports unsupported scales, malformed grammar, excess precision and overflow.
pub fn parse_scaled_decimal(text: &str, scale: u8) -> Result<i128, DecimalError> {
    if scale > 38 {
        return Err(DecimalError::Scale);
    }
    let (negative, digits) = if let Some(rest) = text.strip_prefix('-') {
        (true, rest)
    } else {
        (false, text.strip_prefix('+').unwrap_or(text))
    };
    let (integer, fraction) = digits.split_once('.').map_or((digits, ""), |(i, f)| (i, f));
    if integer.is_empty()
        || !integer.bytes().all(|byte| byte.is_ascii_digit())
        || (digits.contains('.') && fraction.is_empty())
        || !fraction.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Err(DecimalError::Syntax);
    }
    if fraction.len() > usize::from(scale) {
        return Err(DecimalError::Precision);
    }
    let mut magnitude = 0_i128;
    for byte in integer.bytes().chain(fraction.bytes()) {
        let digit = i128::from(byte.saturating_sub(b'0'));
        magnitude = magnitude
            .checked_mul(10)
            .and_then(|value| value.checked_sub(digit))
            .ok_or(DecimalError::Overflow)?;
    }
    for _ in fraction.len()..usize::from(scale) {
        magnitude = magnitude.checked_mul(10).ok_or(DecimalError::Overflow)?;
    }
    if negative {
        Ok(magnitude)
    } else {
        magnitude.checked_neg().ok_or(DecimalError::Overflow)
    }
}

/// Formats a scaled integer with exactly the requested fractional digits.
///
/// # Errors
///
/// Rejects scales above 38.
pub fn format_scaled_decimal(units: i128, scale: u8) -> Result<String, DecimalError> {
    if scale > 38 {
        return Err(DecimalError::Scale);
    }
    let sign = if units < 0 { "-" } else { "" };
    let digits = units.unsigned_abs();
    if scale == 0 {
        return Ok(format!("{sign}{digits}"));
    }
    let divisor = 10_u128
        .checked_pow(u32::from(scale))
        .ok_or(DecimalError::Scale)?;
    let integral = digits.checked_div(divisor).ok_or(DecimalError::Scale)?;
    let fraction = digits.checked_rem(divisor).ok_or(DecimalError::Scale)?;
    let width = usize::from(scale);
    Ok(format!("{sign}{integral}.{fraction:0width$}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_signed_values_with_requested_scale() {
        assert_eq!(parse_scaled_decimal("-1.2", 2), Ok(-120));
        assert_eq!(parse_scaled_decimal("+000", 0), Ok(0));
    }

    #[test]
    fn rejects_invalid_precision_syntax_scale_and_overflow() {
        assert_eq!(
            parse_scaled_decimal("0.123", 2),
            Err(DecimalError::Precision)
        );
        for input in ["", ".", "1.", " .1", "1e2", "+", "1.2.3"] {
            assert_eq!(parse_scaled_decimal(input, 2), Err(DecimalError::Syntax));
        }
        assert_eq!(parse_scaled_decimal("1", 39), Err(DecimalError::Scale));
        assert_eq!(
            parse_scaled_decimal("999999999999999999999999999999999999999999", 0),
            Err(DecimalError::Overflow)
        );
    }

    #[test]
    fn formatted_decimals_round_trip_at_value_and_scale_boundaries() {
        for value in [i128::MIN, -1, 0, 1, i128::MAX] {
            for scale in [0, 1, 38] {
                let formatted =
                    format_scaled_decimal(value, scale).expect("supported decimal scale");
                assert_eq!(parse_scaled_decimal(&formatted, scale), Ok(value));
            }
        }
    }
}
