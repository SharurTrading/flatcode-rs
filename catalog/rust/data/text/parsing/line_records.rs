//! Iterate borrowed logical source lines while retaining original byte spans and explicit line-ending kind.

use std::ops::Range;

/// Line-ending representation found in the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    /// LF terminator.
    Lf,
    /// CRLF terminator.
    CrLf,
    /// No terminator at end of source.
    End,
}

/// One borrowed source line.
#[derive(Debug, PartialEq, Eq)]
pub struct LineRecord<'a> {
    /// Line text excluding its terminator.
    pub text: &'a str,
    /// Original source byte span excluding terminator.
    pub span: Range<usize>,
    /// Terminator classification.
    pub ending: LineEnding,
}

/// Borrowed logical line iterator.
pub struct LineRecords<'a> {
    source: &'a str,
    cursor: usize,
    done: bool,
}

impl<'a> LineRecords<'a> {
    /// Create a line iterator at the beginning of supplied text.
    #[must_use]
    pub const fn new(source: &'a str) -> Self {
        Self {
            source,
            cursor: 0,
            done: false,
        }
    }
}

impl<'a> Iterator for LineRecords<'a> {
    type Item = LineRecord<'a>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let start = self.cursor;
        let remaining = self.source.get(start..)?;
        if let Some((raw, _)) = remaining.split_once('\n') {
            let (content, ending) = raw
                .strip_suffix('\r')
                .map_or((raw, LineEnding::Lf), |content| (content, LineEnding::CrLf));
            let end = start.checked_add(content.len())?;
            self.cursor = start.checked_add(raw.len())?.checked_add(1)?;
            Some(LineRecord {
                text: content,
                span: start..end,
                ending,
            })
        } else {
            self.done = true;
            Some(LineRecord {
                text: remaining,
                span: start..self.source.len(),
                ending: LineEnding::End,
            })
        }
    }
}
impl std::iter::FusedIterator for LineRecords<'_> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_terminator_kind_and_utf8_source_spans() {
        let source = "a\r\n日\n";
        let records = LineRecords::new(source).collect::<Vec<_>>();
        assert_eq!(
            records,
            [
                LineRecord {
                    text: "a",
                    span: 0..1,
                    ending: LineEnding::CrLf
                },
                LineRecord {
                    text: "日",
                    span: 3..6,
                    ending: LineEnding::Lf
                },
                LineRecord {
                    text: "",
                    span: 7..7,
                    ending: LineEnding::End
                }
            ]
        );
    }

    #[test]
    fn keeps_bare_carriage_return_and_empty_final_line() {
        assert_eq!(
            LineRecords::new("a\rb").collect::<Vec<_>>(),
            [LineRecord {
                text: "a\rb",
                span: 0..3,
                ending: LineEnding::End
            }]
        );
        let mut lines = LineRecords::new("");
        assert_eq!(
            lines.next(),
            Some(LineRecord {
                text: "",
                span: 0..0,
                ending: LineEnding::End
            })
        );
        assert_eq!(lines.next(), None);
    }
}
