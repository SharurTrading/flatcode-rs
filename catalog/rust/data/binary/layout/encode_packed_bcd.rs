//! Encode an unsigned number in fixed-width packed binary-coded decimal.

/// Encode an unsigned number in fixed-width packed binary-coded decimal.
///
/// Width is 1 through 10 bytes; returns None if digits do not fit.
#[must_use]
pub fn encode_packed_bcd(mut value: u64, bytes: usize) -> Option<Vec<u8>> {
    if !(1..=10).contains(&bytes) {
        return None;
    }
    let mut result = vec![0; bytes];
    for byte in result.iter_mut().rev() {
        let low = u8::try_from(value % 10).ok()?;
        value /= 10;
        let high = u8::try_from(value % 10).ok()?;
        value /= 10;
        *byte = high << 4 | low;
    }
    (value == 0).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pads_leading_decimal_zeroes() {
        assert_eq!(encode_packed_bcd(123, 3), Some(vec![0, 0x01, 0x23]));
    }

    #[test]
    fn rejects_short_field() {
        assert_eq!(encode_packed_bcd(100, 1), None);
    }
}
