//! Represent an exact byte quantity with explicit decimal and binary parsing units.

use std::{fmt, str::FromStr};

/// Invalid byte quantity notation or unrepresentable value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ByteQuantityError {
    /// A required unsigned decimal amount is missing or malformed.
    Amount,
    /// Input does not use a recognized byte unit suffix.
    Unit,
    /// Amount or scaled byte count exceeds u64.
    Overflow,
}

impl fmt::Display for ByteQuantityError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Amount => "invalid byte amount",
            Self::Unit => "unknown byte unit",
            Self::Overflow => "byte quantity exceeds u64",
        })
    }
}
impl std::error::Error for ByteQuantityError {}

/// Exact unsigned byte quantity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ByteQuantity(u64);

impl ByteQuantity {
    /// Construct from an exact number of bytes.
    #[must_use]
    pub const fn from_bytes(bytes: u64) -> Self {
        Self(bytes)
    }

    /// Extract the exact byte count.
    #[must_use]
    pub const fn bytes(self) -> u64 {
        self.0
    }

    /// Checked addition of two byte quantities.
    #[must_use]
    pub const fn checked_add(self, other: Self) -> Option<Self> {
        match self.0.checked_add(other.0) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }

    /// Checked multiplication by an item count.
    #[must_use]
    pub const fn checked_mul(self, count: u64) -> Option<Self> {
        match self.0.checked_mul(count) {
            Some(value) => Some(Self(value)),
            None => None,
        }
    }
}

impl FromStr for ByteQuantity {
    type Err = ByteQuantityError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let input = input.trim();
        let digits = input.bytes().take_while(u8::is_ascii_digit).count();
        if digits == 0 {
            return Err(ByteQuantityError::Amount);
        }
        let (amount, unit) = input.split_at(digits);
        let unit = unit.trim();
        if unit
            .as_bytes()
            .first()
            .is_some_and(|&byte| matches!(byte, b'.' | b'+' | b'-'))
        {
            return Err(ByteQuantityError::Amount);
        }
        let multiplier = match unit {
            "B" => 1,
            "KB" => 1_000,
            "MB" => 1_000_000,
            "GB" => 1_000_000_000,
            "TB" => 1_000_000_000_000,
            "KiB" => 1 << 10,
            "MiB" => 1 << 20,
            "GiB" => 1 << 30,
            "TiB" => 1 << 40,
            _ => return Err(ByteQuantityError::Unit),
        };
        let amount = amount
            .parse::<u64>()
            .map_err(|_| ByteQuantityError::Overflow)?;
        amount
            .checked_mul(multiplier)
            .map(Self)
            .ok_or(ByteQuantityError::Overflow)
    }
}

impl fmt::Display for ByteQuantity {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} B", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_decimal_and_binary_units() {
        assert_eq!(
            "2 MB".parse::<ByteQuantity>(),
            Ok(ByteQuantity::from_bytes(2_000_000))
        );
        assert_eq!(
            "2MiB".parse::<ByteQuantity>(),
            Ok(ByteQuantity::from_bytes(2_097_152))
        );
    }

    #[test]
    fn distinguishes_missing_amount_unit_and_overflow() {
        assert_eq!("MB".parse::<ByteQuantity>(), Err(ByteQuantityError::Amount));
        assert_eq!("2".parse::<ByteQuantity>(), Err(ByteQuantityError::Unit));
        assert_eq!(
            "18446744073709551615 KiB".parse::<ByteQuantity>(),
            Err(ByteQuantityError::Overflow)
        );
    }

    #[test]
    fn formats_canonical_representation_and_checks_arithmetic() {
        let limit = ByteQuantity::from_bytes(4096);
        assert_eq!(limit.to_string().parse::<ByteQuantity>(), Ok(limit));
        assert_eq!(
            limit.checked_add(ByteQuantity::from_bytes(2)),
            Some(ByteQuantity::from_bytes(4098))
        );
        assert_eq!(ByteQuantity::from_bytes(u64::MAX).checked_mul(2), None);
    }
}
