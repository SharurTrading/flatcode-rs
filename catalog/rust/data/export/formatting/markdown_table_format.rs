//! Format aligned Markdown tables with pipe/newline escaping and UTF-8 scalar width padding.
//!
//! ```rust
//! use app_components::markdown_table_format::format_markdown_table;
//! type ColumnAlign = app_components::markdown_table_format::ColumnAlign;
//!
//! let table = format_markdown_table(
//!     &["Name", "Score"],
//!     &[ColumnAlign::Left, ColumnAlign::Right],
//!     &[&["Ada", "100"], &["Lin|ux", "7"]],
//! );
//! assert_eq!(
//!     table,
//!     Ok(concat!(
//!         "| Name    | Score |\n",
//!         "| :------ | ----: |\n",
//!         "| Ada     |   100 |\n",
//!         "| Lin\\|ux |     7 |",
//!     )
//!     .to_owned())
//! );
//! ```

/// Horizontal alignment applied to one Markdown table column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColumnAlign {
    /// Left-align cells with separator `:---`.
    Left,
    /// Center-align cells with separator `:---:`.
    Center,
    /// Right-align cells with separator `---:`.
    Right,
}

/// Errors returned when validating table dimensions before formatting.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkdownTableError {
    /// Table declared zero columns.
    EmptyColumns,
    /// Alignment count did not match `headers.len()`.
    AlignmentCountMismatch {
        /// Declared header column count.
        expected: usize,
        /// Supplied alignment count.
        actual: usize,
    },
    /// Data row cell count did not match `headers.len()`.
    RowWidthMismatch {
        /// Zero-based data row index.
        row: usize,
        /// Declared header column count.
        expected: usize,
        /// Supplied row cell count.
        actual: usize,
    },
}

fn escape_cell(raw: &str) -> String {
    let mut escaped = String::with_capacity(raw.len());
    let mut chars = raw.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '|' => escaped.push_str("\\|"),
            '\r' => {
                let _ = chars.next_if_eq(&'\n');
                escaped.push_str("<br>");
            }
            '\n' => escaped.push_str("<br>"),
            other => escaped.push(other),
        }
    }
    escaped
}

fn append_separator(out: &mut String, alignments: &[ColumnAlign], widths: &[usize]) {
    out.push('|');
    for (&align, &width) in alignments.iter().zip(widths) {
        out.push(' ');
        match align {
            ColumnAlign::Left => {
                out.push(':');
                for _ in 0..width.saturating_sub(1) {
                    out.push('-');
                }
            }
            ColumnAlign::Right => {
                for _ in 0..width.saturating_sub(1) {
                    out.push('-');
                }
                out.push(':');
            }
            ColumnAlign::Center => {
                out.push(':');
                for _ in 0..width.saturating_sub(2) {
                    out.push('-');
                }
                out.push(':');
            }
        }
        out.push_str(" |");
    }
}

fn append_row(out: &mut String, cells: &[String], alignments: &[ColumnAlign], widths: &[usize]) {
    out.push('|');
    for ((cell, &align), &width) in cells.iter().zip(alignments).zip(widths) {
        let cell_width = cell.chars().count();
        let pad = width.saturating_sub(cell_width);
        let (left_pad, right_pad) = match align {
            ColumnAlign::Left => (0, pad),
            ColumnAlign::Right => (pad, 0),
            ColumnAlign::Center => {
                let left = pad.checked_div(2).unwrap_or(0);
                (left, pad.saturating_sub(left))
            }
        };
        out.push(' ');
        for _ in 0..left_pad {
            out.push(' ');
        }
        out.push_str(cell);
        for _ in 0..right_pad {
            out.push(' ');
        }
        out.push_str(" |");
    }
}

/// Formats an aligned Markdown table without a trailing newline.
///
/// Escapes `|` as `\|` and line breaks (`\r\n`, `\n`, `\r`) as `<br>`. Column widths
/// are measured by UTF-8 scalar count (`chars().count()`) on escaped text with a
/// minimum width of `3` so every separator cell is valid GFM.
///
/// # Errors
/// Returns [`MarkdownTableError`] if there are no columns, if `alignments.len()`
/// differs from `headers.len()`, or if any data row width differs from `headers.len()`.
pub fn format_markdown_table(
    headers: &[&str],
    alignments: &[ColumnAlign],
    rows: &[&[&str]],
) -> Result<String, MarkdownTableError> {
    if headers.is_empty() {
        return Err(MarkdownTableError::EmptyColumns);
    }
    if alignments.len() != headers.len() {
        return Err(MarkdownTableError::AlignmentCountMismatch {
            expected: headers.len(),
            actual: alignments.len(),
        });
    }
    let mut widths = vec![3_usize; headers.len()];
    let escaped_headers: Vec<String> = headers
        .iter()
        .enumerate()
        .map(|(col, raw)| {
            let escaped = escape_cell(raw);
            widths[col] = widths[col].max(escaped.chars().count());
            escaped
        })
        .collect();

    let mut escaped_rows = Vec::with_capacity(rows.len());
    for (row_index, row) in rows.iter().enumerate() {
        if row.len() != headers.len() {
            return Err(MarkdownTableError::RowWidthMismatch {
                row: row_index,
                expected: headers.len(),
                actual: row.len(),
            });
        }
        let escaped_row: Vec<String> = row
            .iter()
            .enumerate()
            .map(|(col, raw)| {
                let escaped = escape_cell(raw);
                widths[col] = widths[col].max(escaped.chars().count());
                escaped
            })
            .collect();
        escaped_rows.push(escaped_row);
    }

    let mut out = String::new();
    append_row(&mut out, &escaped_headers, alignments, &widths);
    out.push('\n');
    append_separator(&mut out, alignments, &widths);
    for row in &escaped_rows {
        out.push('\n');
        append_row(&mut out, row, alignments, &widths);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_left_center_right_with_utf8_scalar_width_and_escaping() {
        let result = format_markdown_table(
            &["A", "Mid", "R"],
            &[ColumnAlign::Left, ColumnAlign::Center, ColumnAlign::Right],
            &[&["café", "a\r\nb\nc\rd", "x|y"], &["z", "ok", "1"]],
        )
        .expect("valid table");
        assert_eq!(
            result,
            concat!(
                "| A    |       Mid        |    R |\n",
                "| :--- | :--------------: | ---: |\n",
                "| café | a<br>b<br>c<br>d | x\\|y |\n",
                "| z    |        ok        |    1 |",
            )
        );
    }

    #[test]
    fn header_only_table_uses_minimum_separator_width() {
        let result = format_markdown_table(
            &["a", "b", "c"],
            &[ColumnAlign::Left, ColumnAlign::Center, ColumnAlign::Right],
            &[],
        )
        .expect("valid header-only table");
        assert_eq!(
            result,
            concat!("| a   |  b  |   c |\n", "| :-- | :-: | --: |",)
        );
    }

    #[test]
    fn rejects_empty_columns_alignment_mismatch_and_ragged_rows() {
        assert_eq!(
            format_markdown_table(&[], &[], &[]),
            Err(MarkdownTableError::EmptyColumns)
        );
        assert_eq!(
            format_markdown_table(&["a", "b"], &[ColumnAlign::Left], &[]),
            Err(MarkdownTableError::AlignmentCountMismatch {
                expected: 2,
                actual: 1,
            })
        );
        assert_eq!(
            format_markdown_table(
                &["a", "b"],
                &[ColumnAlign::Left, ColumnAlign::Left],
                &[&["1"]]
            ),
            Err(MarkdownTableError::RowWidthMismatch {
                row: 0,
                expected: 2,
                actual: 1,
            })
        );
    }
}
