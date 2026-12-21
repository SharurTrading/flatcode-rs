//! Format signed decimal integers with three-digit groups.

/// Format signed decimal integers with three-digit groups.
///
/// Retains sign and complete magnitude, including the i64 minimum value.
// Digit indexes are enumerated within an ASCII decimal string; subtraction never exceeds its length.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn group_decimal_digits(value: i64, separator: char) -> String {
    let digits = value.unsigned_abs().to_string();
    let mut output = String::new();
    if value < 0 {
        output.push('-');
    }
    for (index, digit) in digits.chars().enumerate() {
        if index != 0 && (digits.len() - index).is_multiple_of(3) {
            output.push(separator);
        }
        output.push(digit);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_from_least_significant_end() {
        assert_eq!(group_decimal_digits(-1_234_567, ','), "-1,234,567");
    }

    #[test]
    fn formats_minimum_signed_value() {
        assert_eq!(
            group_decimal_digits(i64::MIN, '_'),
            "-9_223_372_036_854_775_808"
        );
    }
}
