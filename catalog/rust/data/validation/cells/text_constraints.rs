//! Validating text against explicit scalar-count and control-character rules.

/// A text rule configuration error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidTextBounds;

/// A failed text constraint.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TextIssue {
    /// Text has fewer Unicode scalar values than required.
    TooShort,
    /// Text has more Unicode scalar values than allowed.
    TooLong,
    /// Disallowed Unicode control character at a byte offset.
    Control(usize),
}

/// Text constraints with validated inclusive character-count bounds.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct TextConstraints {
    min: usize,
    max: usize,
    allow_controls: bool,
}

impl TextConstraints {
    /// Constructs inclusive Unicode scalar-value count bounds.
    ///
    /// # Errors
    ///
    /// Rejects a minimum above the maximum.
    pub fn new(min: usize, max: usize, allow_controls: bool) -> Result<Self, InvalidTextBounds> {
        if min > max {
            return Err(InvalidTextBounds);
        }
        Ok(Self {
            min,
            max,
            allow_controls,
        })
    }

    /// Reports all failing constraints, with control offsets in input order.
    #[must_use]
    pub fn check(self, text: &str) -> Vec<TextIssue> {
        let count = text.chars().count();
        let mut issues = Vec::new();
        if count < self.min {
            issues.push(TextIssue::TooShort);
        } else if count > self.max {
            issues.push(TextIssue::TooLong);
        }
        if !self.allow_controls {
            issues.extend(
                text.char_indices()
                    .filter(|(_, character)| character.is_control())
                    .map(|(byte, _)| TextIssue::Control(byte)),
            );
        }
        issues
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        assert_eq!(TextConstraints::new(2, 1, false), Err(InvalidTextBounds));
        let rule = TextConstraints::new(1, 2, false).unwrap();
        assert_eq!(rule.check(""), [TextIssue::TooShort]);
        assert_eq!(rule.check("é界"), []);
        assert_eq!(
            rule.check("é\n\t"),
            [
                TextIssue::TooLong,
                TextIssue::Control(2),
                TextIssue::Control(3)
            ]
        );
        assert_eq!(TextConstraints::new(1, 1, true).unwrap().check("\n"), []);
    }
}
