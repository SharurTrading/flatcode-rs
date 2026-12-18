//! Type-checked text export of previously parsed transfer values.

use crate::parse_cell::{CellType, CellValue};
use crate::scaled_decimal::{DecimalError, format_scaled_decimal};

/// Export of a typed cell failed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CellFormatError {
    /// Null or empty text cannot round-trip under the supplied cell policy.
    Missing,
    /// Value variant or decimal scale differs from declared type.
    Type,
    /// Decimal scale is unsupported.
    Decimal(DecimalError),
}

/// Formats a value under a declared type and null policy using the canonical
/// grammar accepted by the corresponding parser.
///
/// # Errors
///
/// Rejects null required values, empty text (which parses as null/error), type
/// mismatches and invalid decimal scales.
pub fn format_typed_cell(
    value: &CellValue,
    kind: CellType,
    nullable: bool,
) -> Result<String, CellFormatError> {
    if let CellType::Decimal(scale) = kind
        && scale > 38
    {
        return Err(CellFormatError::Decimal(DecimalError::Scale));
    }
    match (value, kind) {
        (CellValue::Null, _) if nullable => Ok(String::new()),
        (CellValue::Null, _) => Err(CellFormatError::Missing),
        (CellValue::Text(value), CellType::Text) if value.is_empty() => {
            Err(CellFormatError::Missing)
        }
        (CellValue::Text(value), CellType::Text) => Ok(value.clone()),
        (CellValue::Integer(value), CellType::Integer) => Ok(value.to_string()),
        (CellValue::Unsigned(value), CellType::Unsigned) => Ok(value.to_string()),
        (CellValue::Boolean(value), CellType::Boolean) => Ok(value.to_string()),
        (CellValue::Decimal { units, scale }, CellType::Decimal(expected))
            if *scale == expected =>
        {
            format_scaled_decimal(*units, *scale).map_err(CellFormatError::Decimal)
        }
        _ => Err(CellFormatError::Type),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse_cell::parse_cell;

    #[test]
    fn formatted_values_round_trip_through_parser() {
        for (value, kind) in [
            (CellValue::Integer(i64::MIN), CellType::Integer),
            (CellValue::Unsigned(u64::MAX), CellType::Unsigned),
            (CellValue::Boolean(false), CellType::Boolean),
            (CellValue::Text(" x ".to_owned()), CellType::Text),
            (
                CellValue::Decimal {
                    units: -12,
                    scale: 3,
                },
                CellType::Decimal(3),
            ),
            (CellValue::Null, CellType::Text),
        ] {
            let text = format_typed_cell(&value, kind, true)
                .expect("fixture value matches the nullable cell type");
            assert_eq!(parse_cell(Some(&text), kind, true), Ok(value));
        }
    }

    #[test]
    fn rejects_missing_required_or_empty_text() {
        assert_eq!(
            format_typed_cell(&CellValue::Null, CellType::Text, false),
            Err(CellFormatError::Missing)
        );
        assert_eq!(
            format_typed_cell(&CellValue::Text(String::new()), CellType::Text, true),
            Err(CellFormatError::Missing)
        );
    }

    #[test]
    fn rejects_value_of_wrong_type() {
        assert_eq!(
            format_typed_cell(&CellValue::Integer(1), CellType::Unsigned, true),
            Err(CellFormatError::Type)
        );
    }
}
