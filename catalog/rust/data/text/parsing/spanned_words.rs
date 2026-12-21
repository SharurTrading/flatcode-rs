//! Iterate borrowed Unicode whitespace-delimited words with their original UTF-8 byte spans.

use std::ops::Range;

/// One original borrowed word and its byte range.
#[derive(Debug, PartialEq, Eq)]
pub struct SpannedWord<'a> {
    /// Original word text.
    pub text: &'a str,
    /// Half-open byte range in the source.
    pub span: Range<usize>,
}

/// Zero-copy word iterator retaining source offsets.
pub struct SpannedWords<'a> {
    source: &'a str,
    cursor: usize,
}

impl<'a> SpannedWords<'a> {
    /// Borrow a text source and start at its first byte.
    #[must_use]
    pub const fn new(source: &'a str) -> Self {
        Self { source, cursor: 0 }
    }
}

impl<'a> Iterator for SpannedWords<'a> {
    type Item = SpannedWord<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        let remaining = self.source.get(self.cursor..)?;
        let Some((skipped, _)) = remaining.char_indices().find(|(_, ch)| !ch.is_whitespace())
        else {
            self.cursor = self.source.len();
            return None;
        };
        let start = self.cursor.checked_add(skipped)?;
        let word = self.source.get(start..)?;
        let length = word
            .char_indices()
            .find(|(_, ch)| ch.is_whitespace())
            .map_or(word.len(), |(index, _)| index);
        let end = start.checked_add(length)?;
        self.cursor = end;
        Some(SpannedWord {
            text: self.source.get(start..end)?,
            span: start..end,
        })
    }
}

impl std::iter::FusedIterator for SpannedWords<'_> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_byte_spans_for_multibyte_words() {
        let source = "  é\u{2003}日 x";
        let words = SpannedWords::new(source).collect::<Vec<_>>();
        assert_eq!(
            words,
            [
                SpannedWord {
                    text: "é",
                    span: 2..4
                },
                SpannedWord {
                    text: "日",
                    span: 7..10
                },
                SpannedWord {
                    text: "x",
                    span: 11..12
                }
            ]
        );
        for word in words {
            assert_eq!(&source[word.span], word.text);
        }
    }

    #[test]
    fn skips_blank_input_without_empty_tokens() {
        let mut words = SpannedWords::new(" \n\t");
        assert_eq!(words.next(), None);
        assert_eq!(words.next(), None);
    }
}
