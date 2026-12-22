//! Structured search query parser with explicit syntax diagnostics.
//!
//! ```rust
//! use app_components::query_clauses::parse_query_clauses;
//!
//! let parsed = parse_query_clauses("status:open \"exact phrase\" +rust -legacy");
//! assert_eq!(parsed.issues, []);
//! assert_eq!(
//!     parsed.clauses,
//!     vec![
//!         app_components::query_clauses::QueryClause::FieldFilter {
//!             field: "status",
//!             value: "open"
//!         },
//!         app_components::query_clauses::QueryClause::Phrase(
//!             "exact phrase",
//!         ),
//!         app_components::query_clauses::QueryClause::Required(
//!             "rust",
//!         ),
//!         app_components::query_clauses::QueryClause::Excluded(
//!             "legacy",
//!         ),
//!     ]
//! );
//! ```

/// One parsed search clause borrowing directly from the input query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryClause<'a> {
    /// Unqualified optional search term.
    Optional(&'a str),
    /// Term prefixed with `+` that must match.
    Required(&'a str),
    /// Term prefixed with `-` that must not match.
    Excluded(&'a str),
    /// Standalone double-quoted exact phrase.
    Phrase(&'a str),
    /// `field:value` constraint (field and value both nonempty).
    FieldFilter {
        /// Qualifier name before `:`.
        field: &'a str,
        /// Value after `:`.
        value: &'a str,
    },
}

/// Non-fatal parse diagnostic for malformed user search input.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QueryIssue {
    /// A double-quoted phrase reached end of input without a closing quote.
    UnclosedQuote {
        /// Byte offset of the opening quote.
        offset: usize,
    },
    /// A `+` or `-` marker had no term attached.
    DanglingOperator {
        /// Byte offset of the operator character.
        offset: usize,
    },
    /// A `field:` qualifier had an empty field or value.
    EmptyFieldValue {
        /// Byte offset of the token start.
        offset: usize,
    },
    /// A quote appeared inside a token rather than starting a standalone phrase.
    UnexpectedQuote {
        /// Byte offset of the quote character.
        offset: usize,
    },
}

/// Complete parse result keeping both valid clauses and explicit diagnostics.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParsedQuery<'a> {
    /// Parsed clauses in left-to-right input order.
    pub clauses: Vec<QueryClause<'a>>,
    /// Any syntax issues encountered without dropping surrounding valid clauses.
    pub issues: Vec<QueryIssue>,
}

/// Parses standalone whitespace-delimited tokens into typed clauses using
/// Unicode whitespace rules without panicking or dropping malformed input.
///
/// Quotes are supported as standalone `"exact phrase"` tokens; quotes embedded
/// inside another token emit [`QueryIssue::UnexpectedQuote`].
#[must_use]
pub fn parse_query_clauses(input: &str) -> ParsedQuery<'_> {
    let mut parsed = ParsedQuery::default();
    let mut idx = 0_usize;

    while idx < input.len() {
        let rest = &input[idx..];
        let Some((ws_end, ch)) = rest.char_indices().find(|(_, c)| !c.is_whitespace()) else {
            break;
        };
        let token_start = idx.saturating_add(ws_end);

        if ch == '"' {
            let content_start = token_start.saturating_add(1);
            if let Some(rel_end) = input[content_start..].find('"') {
                let end = content_start.saturating_add(rel_end);
                let phrase = input[content_start..end].trim();
                if !phrase.is_empty() {
                    parsed.clauses.push(QueryClause::Phrase(phrase));
                }
                idx = end.saturating_add(1);
            } else {
                parsed.issues.push(QueryIssue::UnclosedQuote {
                    offset: token_start,
                });
                let remainder = input[content_start..].trim();
                if !remainder.is_empty() {
                    parsed.clauses.push(QueryClause::Phrase(remainder));
                }
                break;
            }
            continue;
        }

        let token_end = input[token_start..]
            .char_indices()
            .find(|(_, c)| c.is_whitespace())
            .map_or(input.len(), |(rel, _)| token_start.saturating_add(rel));
        let token = &input[token_start..token_end];
        if let Some(rel_quote) = token.find('"') {
            parsed.issues.push(QueryIssue::UnexpectedQuote {
                offset: token_start.saturating_add(rel_quote),
            });
        }
        classify_token(token, token_start, &mut parsed);
        idx = token_end;
    }

    parsed
}

fn classify_token<'a>(token: &'a str, offset: usize, parsed: &mut ParsedQuery<'a>) {
    if let Some(rest) = token.strip_prefix('+') {
        if rest.is_empty() {
            parsed.issues.push(QueryIssue::DanglingOperator { offset });
        } else {
            parsed.clauses.push(QueryClause::Required(rest));
        }
        return;
    }
    if let Some(rest) = token.strip_prefix('-') {
        if rest.is_empty() {
            parsed.issues.push(QueryIssue::DanglingOperator { offset });
        } else {
            parsed.clauses.push(QueryClause::Excluded(rest));
        }
        return;
    }
    if let Some((field, value)) = token.split_once(':') {
        if field.is_empty() || value.is_empty() {
            parsed.issues.push(QueryIssue::EmptyFieldValue { offset });
        } else {
            parsed
                .clauses
                .push(QueryClause::FieldFilter { field, value });
        }
        return;
    }
    parsed.clauses.push(QueryClause::Optional(token));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_optional_required_excluded_phrase_and_field_clauses() {
        let parsed = parse_query_clauses("alpha +beta -gamma \"hello world\" tag:v2");
        assert_eq!(parsed.issues, []);
        assert_eq!(
            parsed.clauses,
            vec![
                QueryClause::Optional("alpha"),
                QueryClause::Required("beta"),
                QueryClause::Excluded("gamma"),
                QueryClause::Phrase("hello world"),
                QueryClause::FieldFilter {
                    field: "tag",
                    value: "v2"
                },
            ]
        );
    }

    #[test]
    fn reports_unclosed_quote_with_multibyte_utf8_offset() {
        let parsed = parse_query_clauses("café \"open phrase");
        assert_eq!(
            parsed.clauses,
            vec![
                QueryClause::Optional("café"),
                QueryClause::Phrase("open phrase")
            ]
        );
        assert_eq!(parsed.issues, vec![QueryIssue::UnclosedQuote { offset: 6 }]);
    }

    #[test]
    fn reports_dangling_operators_empty_fields_and_embedded_quotes() {
        let parsed = parse_query_clauses("+ - status: :open -\"bad\" valid");
        assert_eq!(
            parsed.clauses,
            vec![
                QueryClause::Excluded("\"bad\""),
                QueryClause::Optional("valid")
            ]
        );
        assert_eq!(
            parsed.issues,
            vec![
                QueryIssue::DanglingOperator { offset: 0 },
                QueryIssue::DanglingOperator { offset: 2 },
                QueryIssue::EmptyFieldValue { offset: 4 },
                QueryIssue::EmptyFieldValue { offset: 12 },
                QueryIssue::UnexpectedQuote { offset: 19 },
            ]
        );
    }

    #[test]
    fn ignores_empty_quotes_and_unicode_blank_queries() {
        assert_eq!(parse_query_clauses(" \u{00a0} ").clauses, []);
        let empty_phrase = parse_query_clauses("\" \u{00a0} \"");
        assert_eq!(empty_phrase.clauses, []);
        assert_eq!(empty_phrase.issues, []);
    }
}
