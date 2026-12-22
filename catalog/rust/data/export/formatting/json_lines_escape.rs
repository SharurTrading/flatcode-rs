//! Allocation-light RFC 8259 JSON string escaper and bounded NDJSON line writer.
//!
//! ```rust
//! use app_components::json_lines_escape::write_ndjson_line;
//!
//! let mut out = String::new();
//! let written = write_ndjson_line(&mut out, &[("msg", "hi\n\"ok\"")], 64);
//! assert_eq!(written, Ok(21));
//! assert_eq!(out, "{\"msg\":\"hi\\n\\\"ok\\\"\"}\n");
//! ```

const HEX_LOWER: &[u8; 16] = b"0123456789abcdef";

/// Error returned when encoding a JSON string or NDJSON line would exceed a UTF-8 byte budget.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonLineError {
    /// Output required more UTF-8 bytes than `max_bytes`.
    ByteBudgetExceeded {
        /// Configured byte limit for the encoded string or line.
        max_bytes: usize,
        /// Exact UTF-8 byte count required, or `usize::MAX` if length computation overflowed.
        required_bytes: usize,
    },
}

fn escaped_byte_cost(ch: char) -> usize {
    match ch {
        '"' | '\\' | '\u{08}' | '\u{0C}' | '\n' | '\r' | '\t' => 2,
        c if u32::from(c) < 0x20 => 6,
        c => c.len_utf8(),
    }
}

fn quoted_json_len(value: &str) -> Option<usize> {
    let mut total = 2_usize;
    for ch in value.chars() {
        total = total.checked_add(escaped_byte_cost(ch))?;
    }
    Some(total)
}

fn push_escaped_content(out: &mut String, value: &str) {
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if u32::from(c) < 0x20 => {
                let code = u32::from(c);
                let high = usize::try_from((code >> 4) & 0x0f).unwrap_or(0);
                let low = usize::try_from(code & 0x0f).unwrap_or(0);
                out.push_str("\\u00");
                out.push(char::from(HEX_LOWER[high]));
                out.push(char::from(HEX_LOWER[low]));
            }
            c => out.push(c),
        }
    }
}

fn ndjson_line_len(fields: &[(&str, &str)]) -> Option<usize> {
    let mut total = 3_usize; // '{', '}', '\n'
    for (index, (key, value)) in fields.iter().enumerate() {
        if index > 0 {
            total = total.checked_add(1)?; // ','
        }
        total = total.checked_add(quoted_json_len(key)?)?;
        total = total.checked_add(1)?; // ':'
        total = total.checked_add(quoted_json_len(value)?)?;
    }
    Some(total)
}

/// Appends an RFC 8259 quoted JSON string to `out` if it fits within `max_bytes`.
///
/// The full required byte length is computed before writing, so an overflow error
/// never leaves partial output in `out`. Non-control UTF-8 scalars are written verbatim.
///
/// # Errors
/// Returns [`JsonLineError::ByteBudgetExceeded`] if the encoded string exceeds `max_bytes`.
pub fn write_json_string(
    out: &mut String,
    value: &str,
    max_bytes: usize,
) -> Result<usize, JsonLineError> {
    let required_bytes = quoted_json_len(value).ok_or(JsonLineError::ByteBudgetExceeded {
        max_bytes,
        required_bytes: usize::MAX,
    })?;
    if required_bytes > max_bytes {
        return Err(JsonLineError::ByteBudgetExceeded {
            max_bytes,
            required_bytes,
        });
    }
    out.reserve(required_bytes);
    out.push('"');
    push_escaped_content(out, value);
    out.push('"');
    Ok(required_bytes)
}

/// Appends a flat key-value JSON object line terminated by `\n` if it fits within `max_bytes`.
///
/// Fields are emitted in input order; callers are responsible for unique keys.
/// The exact byte length is verified before mutating `out`, guaranteeing no partial line leakage.
///
/// # Errors
/// Returns [`JsonLineError::ByteBudgetExceeded`] if the encoded line exceeds `max_bytes`.
pub fn write_ndjson_line(
    out: &mut String,
    fields: &[(&str, &str)],
    max_bytes: usize,
) -> Result<usize, JsonLineError> {
    let required_bytes = ndjson_line_len(fields).ok_or(JsonLineError::ByteBudgetExceeded {
        max_bytes,
        required_bytes: usize::MAX,
    })?;
    if required_bytes > max_bytes {
        return Err(JsonLineError::ByteBudgetExceeded {
            max_bytes,
            required_bytes,
        });
    }
    out.reserve(required_bytes);
    out.push('{');
    for (index, (key, value)) in fields.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push('"');
        push_escaped_content(out, key);
        out.push_str("\":\"");
        push_escaped_content(out, value);
        out.push('"');
    }
    out.push_str("}\n");
    Ok(required_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_all_rfc8259_mandatory_and_control_characters() {
        let mut out = String::new();
        let input = "\"\\\u{08}\u{0C}\n\r\t\u{00}\u{1F}/é";
        let expected = "\"\\\"\\\\\\b\\f\\n\\r\\t\\u0000\\u001f/é\"";
        let written = write_json_string(&mut out, input, expected.len()).expect("exact budget");
        assert_eq!(written, expected.len());
        assert_eq!(out, expected);
    }

    #[test]
    fn enforces_exact_utf8_byte_budget_without_partial_leakage() {
        let mut out = String::from("{\"prior\":1}\n");
        let snapshot = out.clone();
        let fields = [("emoji", "😀")];
        let exact = "{\"emoji\":\"😀\"}\n".len();
        assert_eq!(
            write_ndjson_line(&mut out, &fields, exact.saturating_sub(1)),
            Err(JsonLineError::ByteBudgetExceeded {
                max_bytes: exact.saturating_sub(1),
                required_bytes: exact,
            })
        );
        assert_eq!(out, snapshot);
        assert_eq!(write_ndjson_line(&mut out, &fields, exact), Ok(exact));
        assert_eq!(out, "{\"prior\":1}\n{\"emoji\":\"😀\"}\n");
    }

    #[test]
    fn encodes_empty_object_line_and_multiple_fields() {
        let mut out = String::new();
        assert_eq!(write_ndjson_line(&mut out, &[], 3), Ok(3));
        assert_eq!(out, "{}\n");
        assert_eq!(
            write_ndjson_line(&mut out, &[("a", "1"), ("b", "2")], 20),
            Ok(18)
        );
        assert_eq!(out, "{}\n{\"a\":\"1\",\"b\":\"2\"}\n");
    }
}
