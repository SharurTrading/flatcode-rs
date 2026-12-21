//! Recover a signed integer from alternating nonnegative encodings around zero.

/// Recover a signed integer from alternating nonnegative encodings around zero.
///
/// Every u64 decodes to exactly one i64.
#[must_use]
pub fn zigzag_to_integer(value: u64) -> i64 {
    let magnitude = i64::from_ne_bytes((value >> 1).to_ne_bytes());
    if value & 1 == 0 {
        magnitude
    } else {
        !magnitude
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_alternating_signs() {
        assert_eq!([0, 1, 2, 3, 4].map(zigzag_to_integer), [0, -1, 1, -2, 2]);
    }

    #[test]
    fn recovers_extrema() {
        assert_eq!(
            [zigzag_to_integer(u64::MAX), zigzag_to_integer(u64::MAX - 1)],
            [i64::MIN, i64::MAX]
        );
    }
}
