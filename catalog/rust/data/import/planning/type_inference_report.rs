//! Infer the narrowest exact column type across tabular string cells.
//!
//! ```rust
//! use app_components::type_inference_report::type_inference_report;
//!
//! let rows: [&[Option<&str>]; 3] = [
//!     &[Some("true"), Some("42")],
//!     &[Some("false"), Some("-7")],
//!     &[None, Some("   ")],
//! ];
//! let report = type_inference_report(2, &rows, 3);
//! assert!(matches!(
//!     report.as_deref(),
//!     Ok([first, second])
//!         if first.inferred == app_components::type_inference_report::InferredType::Bool
//!             && first.missing_count == 1
//!             && second.inferred == app_components::type_inference_report::InferredType::Signed
//!             && second.blank_count == 1
//! ));
//! ```

/// Narrowest exact type that represents all observed non-blank values in a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InferredType {
    /// Every row was `None` or whitespace-only.
    AllMissing,
    /// Exact lowercase `"true"` or `"false"`.
    Bool,
    /// ASCII digits parseable as `u128` without a leading sign.
    Unsigned,
    /// Signed integer parseable as `i128` (including leading `+` or `-`).
    Signed,
    /// Finite fixed-point decimal with ASCII digits on both sides of a single `.`.
    Decimal,
    /// General UTF-8 text that does not fit a narrower exact type.
    Text,
}

/// Summary statistics and sample conflicts for one table column.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ColumnTypeReport {
    /// Narrowest exact type covering every observed non-blank cell.
    pub inferred: InferredType,
    /// Number of rows with `None`.
    pub missing_count: usize,
    /// Number of rows with `Some(text)` where `text.trim()` is empty.
    pub blank_count: usize,
    /// Number of rows with a non-blank value.
    pub observed_count: usize,
    /// Total count of rows incompatible with the column's initial non-text type.
    pub conflict_count: usize,
    /// Up to `max_conflicts` zero-based row indices incompatible with the initial type.
    pub conflict_rows: Vec<usize>,
}

/// Error returned when a row does not match the declared table width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypeInferenceError {
    /// A row had a different number of cells than `width`.
    RowWidthMismatch {
        /// Zero-based row index.
        row: usize,
        /// Declared column count.
        expected: usize,
        /// Observed column count.
        actual: usize,
    },
}

fn is_unsigned_digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}

fn is_decimal(text: &str) -> bool {
    let unsigned = text
        .strip_prefix('-')
        .or_else(|| text.strip_prefix('+'))
        .unwrap_or(text);
    let Some((whole, frac)) = unsigned.split_once('.') else {
        return false;
    };
    is_unsigned_digits(whole) && is_unsigned_digits(frac)
}

fn classify_trimmed(text: &str) -> InferredType {
    if text == "true" || text == "false" {
        return InferredType::Bool;
    }
    if is_unsigned_digits(text) && text.parse::<u128>().is_ok() {
        return InferredType::Unsigned;
    }
    if let Some(digits) = text.strip_prefix('-').or_else(|| text.strip_prefix('+'))
        && is_unsigned_digits(digits)
        && text.parse::<i128>().is_ok()
    {
        return InferredType::Signed;
    }
    if is_decimal(text) {
        return InferredType::Decimal;
    }
    InferredType::Text
}

fn widen_type(current: InferredType, observed: InferredType) -> (InferredType, bool) {
    use InferredType::{AllMissing, Decimal, Signed, Text, Unsigned};
    if current == AllMissing {
        return (observed, false);
    }
    if current == observed {
        return (current, false);
    }
    match (current, observed) {
        (Unsigned, Signed) | (Signed, Unsigned) => (Signed, false),
        (Unsigned | Signed, Decimal) | (Decimal, Unsigned | Signed) => (Decimal, false),
        (Text, _) => (Text, false),
        _ => (Text, true),
    }
}

fn record_cell(
    report: &mut ColumnTypeReport,
    initial: &mut Option<InferredType>,
    row_index: usize,
    cell: Option<&str>,
    max_conflicts: usize,
) {
    let Some(raw) = cell else {
        report.missing_count = report.missing_count.saturating_add(1);
        return;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        report.blank_count = report.blank_count.saturating_add(1);
        return;
    }
    report.observed_count = report.observed_count.saturating_add(1);
    let observed = classify_trimmed(trimmed);
    let base = *initial.get_or_insert(observed);
    let (widened, _) = widen_type(report.inferred, observed);
    report.inferred = widened;
    if base != InferredType::Text {
        let (_, conflicted) = widen_type(base, observed);
        if conflicted {
            report.conflict_count = report.conflict_count.saturating_add(1);
            if report.conflict_rows.len() < max_conflicts {
                report.conflict_rows.push(row_index);
            }
        }
    }
}

/// Infers the narrowest exact type for each column across `rows`.
///
/// Missing (`None`) and blank (whitespace-only) cells are counted separately and
/// do not widen a column's inferred type. Numeric types widen monotonically from
/// `Unsigned` to `Signed` to `Decimal` without recording conflicts; values
/// incompatible with the column's first non-blank, non-`Text` type widen the
/// column to `Text` and record up to `max_conflicts` row indices.
///
/// # Errors
/// Returns [`TypeInferenceError::RowWidthMismatch`] if any row length differs from `width`.
pub fn type_inference_report(
    width: usize,
    rows: &[&[Option<&str>]],
    max_conflicts: usize,
) -> Result<Vec<ColumnTypeReport>, TypeInferenceError> {
    let mut reports = vec![
        ColumnTypeReport {
            inferred: InferredType::AllMissing,
            missing_count: 0,
            blank_count: 0,
            observed_count: 0,
            conflict_count: 0,
            conflict_rows: Vec::new(),
        };
        width
    ];
    let mut initials = vec![None; width];
    for (row_index, row) in rows.iter().enumerate() {
        if row.len() != width {
            return Err(TypeInferenceError::RowWidthMismatch {
                row: row_index,
                expected: width,
                actual: row.len(),
            });
        }
        for ((report, initial), &cell) in reports.iter_mut().zip(initials.iter_mut()).zip(*row) {
            record_cell(report, initial, row_index, cell, max_conflicts);
        }
    }
    Ok(reports)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn infers_all_exact_column_types_and_missing_blank_counts() {
        let rows: [&[Option<&str>]; 4] = [
            &[
                None,
                Some("true"),
                Some("10"),
                Some("1"),
                Some("1"),
                Some("a"),
            ],
            &[
                Some("  "),
                Some("false"),
                Some("20"),
                Some("-5"),
                Some("2.5"),
                Some("10"),
            ],
            &[
                Some("\u{00a0}"),
                None,
                Some("0"),
                Some("+3"),
                Some("-0.25"),
                Some("true"),
            ],
            &[None, Some(" "), None, None, Some("3"), None],
        ];
        let report = type_inference_report(6, &rows, 2).expect("rectangular table");
        assert_eq!(report[0].inferred, InferredType::AllMissing);
        assert_eq!(report[0].missing_count, 2);
        assert_eq!(report[0].blank_count, 2);
        assert_eq!(report[0].observed_count, 0);
        assert_eq!(report[0].conflict_rows, []);
        assert_eq!(report[1].inferred, InferredType::Bool);
        assert_eq!(report[1].missing_count, 1);
        assert_eq!(report[1].blank_count, 1);
        assert_eq!(report[1].observed_count, 2);
        assert_eq!(report[2].inferred, InferredType::Unsigned);
        assert_eq!(report[3].inferred, InferredType::Signed);
        assert_eq!(report[4].inferred, InferredType::Decimal);
        assert_eq!(report[5].inferred, InferredType::Text);
        assert_eq!(report[5].conflict_rows, []);
    }

    #[test]
    fn widens_to_text_and_caps_conflict_sample_indices() {
        let rows: [&[Option<&str>]; 5] = [
            &[Some("100")],
            &[Some("bad")],
            &[Some("200")],
            &[Some("true")],
            &[Some("also_bad")],
        ];
        let report = type_inference_report(1, &rows, 2).expect("valid rows");
        assert_eq!(report[0].inferred, InferredType::Text);
        assert_eq!(report[0].conflict_count, 3);
        assert_eq!(report[0].conflict_rows, [1, 3]);
    }

    #[test]
    fn rejects_numeric_overflow_and_malformed_decimals_as_text() {
        let huge = "340282366920938463463374607431768211456";
        let rows: [&[Option<&str>]; 4] = [
            &[Some(huge), Some(".5"), Some("5."), Some("1.2.3")],
            &[Some("1"), Some("2.0"), Some("3.0"), Some("4.0")],
            &[Some("2"), Some("1"), Some("2"), Some("3")],
            &[Some("3"), Some("3"), Some("4"), Some("5")],
        ];
        let report = type_inference_report(4, &rows, 4).expect("valid shape");
        for col in report {
            assert_eq!(col.inferred, InferredType::Text);
        }
    }

    #[test]
    fn handles_zero_width_and_rejects_ragged_rows() {
        let empty_rows: [&[Option<&str>]; 0] = [];
        assert_eq!(type_inference_report(0, &empty_rows, 2), Ok(vec![]));
        let ragged: [&[Option<&str>]; 2] = [&[Some("a"), Some("b")], &[Some("c")]];
        assert_eq!(
            type_inference_report(2, &ragged, 2),
            Err(TypeInferenceError::RowWidthMismatch {
                row: 1,
                expected: 2,
                actual: 1,
            })
        );
    }

    #[test]
    fn zero_conflict_cap_still_counts_total_conflicts() {
        let rows: [&[Option<&str>]; 2] = [&[Some("true")], &[Some("123")]];
        let report = type_inference_report(1, &rows, 0).expect("valid rows");
        assert_eq!(report[0].inferred, InferredType::Text);
        assert_eq!(report[0].conflict_count, 1);
        assert_eq!(report[0].conflict_rows, []);
    }
}
