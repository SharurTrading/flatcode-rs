//! Own text that remains nonblank and within a fixed encoded-byte limit across replacement.

/// Text did not satisfy the nonblank byte-bounded invariant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonblankIssue {
    /// No nonwhitespace characters are present.
    Blank,
    /// Encoded text exceeds the caller byte limit.
    Budget,
}

/// Rejected text retaining its original owned bytes.
#[derive(Debug, PartialEq, Eq)]
pub struct NonblankError {
    /// Original rejected value.
    pub value: String,
    /// Validation failure.
    pub issue: NonblankIssue,
}

/// Nonblank owned text protected by a retained byte limit.
#[derive(Debug, PartialEq, Eq)]
pub struct BoundedNonblankText {
    value: String,
    max_bytes: usize,
}

fn check(value: &str, max_bytes: usize) -> Result<(), NonblankIssue> {
    if value.len() > max_bytes {
        return Err(NonblankIssue::Budget);
    }
    if value.trim().is_empty() {
        return Err(NonblankIssue::Blank);
    }
    Ok(())
}

impl BoundedNonblankText {
    /// Construct a nonblank text value under the configured encoded-byte limit.
    ///
    /// # Errors
    /// Returns rejected original text when blank or over budget.
    pub fn new(value: String, max_bytes: usize) -> Result<Self, NonblankError> {
        if let Err(issue) = check(&value, max_bytes) {
            return Err(NonblankError { value, issue });
        }
        Ok(Self { value, max_bytes })
    }

    /// Borrow the original validated text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }

    /// Borrow text with leading and trailing whitespace removed.
    #[must_use]
    pub fn trimmed(&self) -> &str {
        self.value.trim()
    }

    /// Replace text only after checking the retained validation limits.
    ///
    /// # Errors
    /// Returns rejected original candidate without changing stored text.
    pub fn replace(&mut self, candidate: String) -> Result<String, NonblankError> {
        if let Err(issue) = check(&candidate, self.max_bytes) {
            return Err(NonblankError {
                value: candidate,
                issue,
            });
        }
        Ok(std::mem::replace(&mut self.value, candidate))
    }

    /// Consume validated state and return original owned text.
    #[must_use]
    pub fn into_string(self) -> String {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_input_whitespace_and_borrows_trimmed_view() {
        let text = BoundedNonblankText::new(String::from("  é "), 5).expect("nonblank");
        assert_eq!(text.as_str(), "  é ");
        assert_eq!(text.trimmed(), "é");
        assert!(std::ptr::eq(
            text.trimmed(),
            std::ptr::from_ref(&text.as_str()[2..4])
        ));
    }

    #[test]
    fn rejects_blank_and_byte_limit_replacements_without_mutation() {
        let mut text = BoundedNonblankText::new(String::from("yes"), 3).expect("valid");
        assert_eq!(
            text.replace(String::from(" ")),
            Err(NonblankError {
                value: String::from(" "),
                issue: NonblankIssue::Blank
            })
        );
        assert_eq!(
            text.replace(String::from("éé")),
            Err(NonblankError {
                value: String::from("éé"),
                issue: NonblankIssue::Budget
            })
        );
        assert_eq!(text.as_str(), "yes");
        assert_eq!(text.replace(String::from("no")), Ok(String::from("yes")));
        assert_eq!(text.into_string(), "no");
    }
}
