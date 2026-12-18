//! Explicit text-to-value conversion for typed imports.

use crate::scaled_decimal::{DecimalError, parse_scaled_decimal};

/// Supported data transfer types.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CellType {
    /// UTF-8 text.
    Text,
    /// Signed 64-bit integer.
    Integer,
    /// Unsigned 64-bit integer.
    Unsigned,
    /// Exact lowercase true or false.
    Boolean,
    /// Fixed-scale signed 128-bit decimal.
    Decimal(u8),
}

/// Parsed transfer value.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub enum CellValue {
    /// Absent or blank nullable input.
    Null,
    /// UTF-8 text.
    Text(String),
    /// Signed integer.
    Integer(i64),
    /// Unsigned integer.
    Unsigned(u64),
    /// Boolean.
    Boolean(bool),
    /// Exact decimal with explicit scale.
    Decimal {
        /// Scaled integer.
        units: i128,
        /// Number of fractional digits.
        scale: u8,
    },
}

/// Invalid typed cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CellError {
    /// Missing or blank required value.
    Required,
    /// Invalid signed or unsigned integer syntax or range.
    Integer,
    /// Unsupported boolean spelling.
    Boolean,
    /// Exact decimal conversion failed.
    Decimal(DecimalError),
}

/// Converts one optional text cell using an explicit type and nullable policy.
///
/// Empty strings become null when nullable; required cells reject missing and
/// empty strings. Nonempty text is unchanged. No implicit whitespace trimming.
///
/// # Errors
///
/// Reports required cell absence, numeric syntax/range errors and invalid booleans.
pub fn parse_cell(
    input: Option<&str>,
    kind: CellType,
    nullable: bool,
) -> Result<CellValue, CellError> {
    if let CellType::Decimal(scale) = kind
        && scale > 38
    {
        return Err(CellError::Decimal(DecimalError::Scale));
    }
    let Some(input) = input.filter(|input| !input.is_empty()) else {
        return if nullable {
            Ok(CellValue::Null)
        } else {
            Err(CellError::Required)
        };
    };
    match kind {
        CellType::Text => Ok(CellValue::Text(input.to_owned())),
        CellType::Integer => input
            .parse()
            .map(CellValue::Integer)
            .map_err(|_| CellError::Integer),
        CellType::Unsigned => input
            .parse()
            .map(CellValue::Unsigned)
            .map_err(|_| CellError::Integer),
        CellType::Boolean => match input {
            "true" => Ok(CellValue::Boolean(true)),
            "false" => Ok(CellValue::Boolean(false)),
            _ => Err(CellError::Boolean),
        },
        CellType::Decimal(scale) => parse_scaled_decimal(input, scale)
            .map(|units| CellValue::Decimal { units, scale })
            .map_err(CellError::Decimal),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_text_verbatim_and_distinguishes_required_from_nullable() {
        assert_eq!(
            parse_cell(Some(" x "), CellType::Text, false),
            Ok(CellValue::Text(" x ".to_owned()))
        );
        assert_eq!(parse_cell(None, CellType::Text, true), Ok(CellValue::Null));
        assert_eq!(
            parse_cell(Some(""), CellType::Text, false),
            Err(CellError::Required)
        );
    }

    #[test]
    fn parses_signed_integer_and_rejects_negative_unsigned() {
        assert_eq!(
            parse_cell(Some("-2"), CellType::Integer, false),
            Ok(CellValue::Integer(-2))
        );
        assert_eq!(
            parse_cell(Some("-2"), CellType::Unsigned, true),
            Err(CellError::Integer)
        );
    }

    #[test]
    fn accepts_lowercase_boolean_and_rejects_uppercase() {
        assert_eq!(
            parse_cell(Some("TRUE"), CellType::Boolean, false),
            Err(CellError::Boolean)
        );
        assert_eq!(
            parse_cell(Some("false"), CellType::Boolean, false),
            Ok(CellValue::Boolean(false))
        );
    }

    #[test]
    fn parses_decimal_and_rejects_invalid_scale_even_for_null() {
        assert_eq!(
            parse_cell(Some("1.2"), CellType::Decimal(2), false),
            Ok(CellValue::Decimal {
                units: 120,
                scale: 2
            })
        );
        assert_eq!(
            parse_cell(None, CellType::Decimal(39), true),
            Err(CellError::Decimal(DecimalError::Scale))
        );
    }
}
