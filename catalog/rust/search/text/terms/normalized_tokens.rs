//! Search tokenizer with stop-word exclusion, length filter and original byte spans.
//!
//! ```rust
//! use app_components::normalized_tokens::normalized_tokens;
//! use app_components::normalized_tokens::TokenOptions;
//!
//! let opts = TokenOptions {
//!     min_chars: 2,
//!     stop_words: &["the", "of"],
//! };
//! let tokens = normalized_tokens("The Book of Rust!", &opts);
//! assert_eq!(tokens.len(), 2);
//! assert_eq!(tokens[0].term, "book");
//! assert_eq!(tokens[0].span, 4..8);
//! assert_eq!(tokens[1].term, "rust");
//! assert_eq!(tokens[1].span, 12..16);
//! ```

use crate::term_spans::term_spans;
use std::ops::Range;

/// Caller-supplied normalization rules for [`normalized_tokens`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TokenOptions<'a> {
    /// Minimum Unicode scalar count (after lowercasing) required to keep a token.
    pub min_chars: usize,
    /// Lowercase stop words excluded after normalization.
    pub stop_words: &'a [&'a str],
}

/// A normalized searchable token anchored to its original UTF-8 byte range.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedToken {
    /// Lowercased alphanumeric token text.
    pub term: String,
    /// Original byte span in the source string (safe for slicing and highlighting).
    pub span: Range<usize>,
}

/// Tokenizes `text` via [`term_spans`], lowercases each word, filters by
/// post-lowercase scalar count and stop words, and retains original spans.
#[must_use]
pub fn normalized_tokens(text: &str, options: &TokenOptions<'_>) -> Vec<NormalizedToken> {
    let mut out = Vec::new();
    for span in term_spans(text) {
        let term = text[span.clone()].to_lowercase();
        if term.chars().count() < options.min_chars {
            continue;
        }
        if options.stop_words.contains(&term.as_str()) {
            continue;
        }
        out.push(NormalizedToken { term, span });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_stop_words_and_short_tokens_while_keeping_original_spans() {
        let text = "A quick, brown fox of the 90s!";
        let opts = TokenOptions {
            min_chars: 2,
            stop_words: &["of", "the"],
        };
        let tokens = normalized_tokens(text, &opts);
        let pairs: Vec<(&str, &str)> = tokens
            .iter()
            .map(|tok| (tok.term.as_str(), &text[tok.span.clone()]))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("quick", "quick"),
                ("brown", "brown"),
                ("fox", "fox"),
                ("90s", "90s")
            ]
        );
    }

    #[test]
    fn measures_min_chars_after_lowercasing_and_preserves_utf8_spans() {
        let text = "İstanbul İ x";
        let opts = TokenOptions {
            min_chars: 2,
            stop_words: &[],
        };
        let tokens = normalized_tokens(text, &opts);
        assert_eq!(tokens.len(), 2);
        assert_eq!(tokens[0].term, "i\u{307}stanbul");
        assert_eq!(&text[tokens[0].span.clone()], "İstanbul");
        assert_eq!(tokens[1].term, "i\u{307}");
        assert_eq!(&text[tokens[1].span.clone()], "İ");
    }

    #[test]
    fn punctuation_only_and_empty_inputs_emit_no_tokens() {
        let opts = TokenOptions::default();
        assert_eq!(normalized_tokens("", &opts), []);
        assert_eq!(normalized_tokens("... --- !!!", &opts), []);
    }
}
