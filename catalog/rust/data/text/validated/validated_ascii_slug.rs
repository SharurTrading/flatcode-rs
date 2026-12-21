//! Validate an owned ASCII slug for stable lowercase identifier use without silent normalization.

use std::{borrow::Borrow, fmt, str::FromStr};

/// Why a slug failed validation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlugIssue {
    /// Slug is empty.
    Empty,
    /// A byte is outside the allowed alphabet or a hyphen is misplaced.
    InvalidByte(usize),
}

/// Rejected slug retaining its original owned string.
#[derive(Debug, PartialEq, Eq)]
pub struct SlugError {
    /// Original text.
    pub text: String,
    /// Reason for rejection.
    pub issue: SlugIssue,
}

/// ASCII lowercase identifier with validated hyphen placement.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AsciiSlug(String);

fn validate(text: &str) -> Result<(), SlugIssue> {
    let bytes = text.as_bytes();
    if bytes.is_empty() {
        return Err(SlugIssue::Empty);
    }
    for (index, &byte) in bytes.iter().enumerate() {
        if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            continue;
        }
        let hyphen = byte == b'-'
            && index != 0
            && index.saturating_add(1) < bytes.len()
            && bytes[index.saturating_sub(1)] != b'-';
        if !hyphen {
            return Err(SlugIssue::InvalidByte(index));
        }
    }
    Ok(())
}

impl TryFrom<String> for AsciiSlug {
    type Error = SlugError;
    fn try_from(text: String) -> Result<Self, Self::Error> {
        match validate(&text) {
            Ok(()) => Ok(Self(text)),
            Err(issue) => Err(SlugError { text, issue }),
        }
    }
}

impl FromStr for AsciiSlug {
    type Err = SlugIssue;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        validate(text)?;
        Ok(Self(text.to_owned()))
    }
}

impl AsciiSlug {
    /// Borrow the validated identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume the slug and recover its value.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl fmt::Display for AsciiSlug {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Borrow<str> for AsciiSlug {
    fn borrow(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_identifier_and_supports_borrowed_key_lookup() {
        let slug = "north-12".parse::<AsciiSlug>().expect("valid");
        assert_eq!(slug.as_str(), "north-12");
        assert_eq!(slug.to_string(), "north-12");
        let map = std::collections::BTreeMap::from([(slug, 7)]);
        assert_eq!(map.get("north-12"), Some(&7));
    }

    #[test]
    fn rejects_malformed_owned_text_without_losing_it() {
        let result = AsciiSlug::try_from(String::from("bad--slug"));
        assert_eq!(
            result,
            Err(SlugError {
                text: String::from("bad--slug"),
                issue: SlugIssue::InvalidByte(4)
            })
        );
    }

    #[test]
    fn rejects_empty_non_ascii_and_boundary_hyphens() {
        assert_eq!("".parse::<AsciiSlug>(), Err(SlugIssue::Empty));
        assert_eq!("é".parse::<AsciiSlug>(), Err(SlugIssue::InvalidByte(0)));
        assert_eq!("-bad".parse::<AsciiSlug>(), Err(SlugIssue::InvalidByte(0)));
        assert_eq!("bad-".parse::<AsciiSlug>(), Err(SlugIssue::InvalidByte(3)));
    }
}
