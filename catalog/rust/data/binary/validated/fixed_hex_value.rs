//! Represent a fixed-width byte identifier with exact hexadecimal parsing and canonical lowercase display.

use std::{borrow::Borrow, fmt, str::FromStr};

/// Invalid fixed-width hexadecimal identifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HexValueError {
    /// Encoded identifier width cannot be represented.
    Width,
    /// Input byte length differs from the exact encoded width.
    Length {
        /// Required text byte count.
        expected: usize,
        /// Actual input byte count.
        actual: usize,
    },
    /// Nonhexadecimal digit at the original byte position.
    Digit(usize),
}

impl fmt::Display for HexValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Width => f.write_str("hexadecimal width is unrepresentable"),
            Self::Length { expected, actual } => {
                write!(f, "expected {expected} hexadecimal bytes, got {actual}")
            }
            Self::Digit(index) => write!(f, "invalid hexadecimal digit at byte {index}"),
        }
    }
}
impl std::error::Error for HexValueError {}

/// Fixed-width byte identifier.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FixedHexValue<const N: usize>([u8; N]);

impl<const N: usize> From<[u8; N]> for FixedHexValue<N> {
    fn from(bytes: [u8; N]) -> Self {
        Self(bytes)
    }
}

impl<const N: usize> FixedHexValue<N> {
    /// Borrow the fixed-width bytes.
    #[must_use]
    pub const fn bytes(&self) -> &[u8; N] {
        &self.0
    }

    /// Consume the identifier and return its bytes.
    #[must_use]
    pub const fn into_bytes(self) -> [u8; N] {
        self.0
    }
}

impl<const N: usize> FromStr for FixedHexValue<N> {
    type Err = HexValueError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let expected = N.checked_mul(2).ok_or(HexValueError::Width)?;
        if text.len() != expected {
            return Err(HexValueError::Length {
                expected,
                actual: text.len(),
            });
        }
        let mut bytes = [0; N];
        let mut digits = text.bytes().enumerate();
        for byte in &mut bytes {
            let (high_index, high) = digits.next().ok_or(HexValueError::Width)?;
            let (low_index, low) = digits.next().ok_or(HexValueError::Width)?;
            let high = char::from(high)
                .to_digit(16)
                .ok_or(HexValueError::Digit(high_index))?;
            let low = char::from(low)
                .to_digit(16)
                .ok_or(HexValueError::Digit(low_index))?;
            *byte = u8::try_from(high << 4 | low).map_err(|_| HexValueError::Digit(high_index))?;
        }
        Ok(Self(bytes))
    }
}

impl<const N: usize> fmt::Display for FixedHexValue<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in &self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl<const N: usize> Borrow<[u8; N]> for FixedHexValue<N> {
    fn borrow(&self) -> &[u8; N] {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fixed_width_mixed_case_and_displays_canonical_lowercase() {
        let value = "00aF".parse::<FixedHexValue<2>>().expect("hex");
        assert_eq!(value.bytes(), &[0, 175]);
        assert_eq!(value.to_string(), "00af");
        assert_eq!(FixedHexValue::from([0, 175]), value);
        let map = std::collections::BTreeMap::from([(value, 7)]);
        assert_eq!(map.get(&[0, 175]), Some(&7));
    }

    #[test]
    fn distinguishes_wrong_width_from_invalid_digit() {
        assert_eq!(
            "abc".parse::<FixedHexValue<2>>(),
            Err(HexValueError::Length {
                expected: 4,
                actual: 3
            })
        );
        assert_eq!(
            "0x12".parse::<FixedHexValue<2>>(),
            Err(HexValueError::Digit(1))
        );
    }
}
