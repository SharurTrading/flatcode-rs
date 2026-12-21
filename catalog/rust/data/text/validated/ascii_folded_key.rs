//! Canonicalize ASCII case for an owned key while rejecting non-ASCII inputs with their original value.

use std::{borrow::Borrow, fmt};

/// Input rejected because ASCII folding is not defined for a non-ASCII byte.
#[derive(Debug, PartialEq, Eq)]
pub struct NonAsciiKey {
    /// Original input text, unchanged.
    pub original: String,
    /// Byte index of the first non-ASCII character.
    pub index: usize,
}

/// Owned ASCII key normalized to lowercase.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AsciiFoldedKey(String);

impl TryFrom<String> for AsciiFoldedKey {
    type Error = NonAsciiKey;
    fn try_from(mut input: String) -> Result<Self, Self::Error> {
        if let Some(index) = input.bytes().position(|byte| !byte.is_ascii()) {
            return Err(NonAsciiKey {
                original: input,
                index,
            });
        }
        input.make_ascii_lowercase();
        Ok(Self(input))
    }
}

impl AsciiFoldedKey {
    /// Borrow the canonical lowercase text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Consume the key and recover its canonical text.
    #[must_use]
    pub fn into_string(self) -> String {
        self.0
    }
}

impl Borrow<str> for AsciiFoldedKey {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for AsciiFoldedKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_case_and_preserves_string_key_semantics() {
        let first = AsciiFoldedKey::try_from(String::from("Alpha")).expect("ASCII");
        let second = AsciiFoldedKey::try_from(String::from("ALPHA")).expect("ASCII");
        assert_eq!(first, second);
        assert_eq!(first.as_str(), "alpha");
        let map = std::collections::BTreeMap::from([(first, 4)]);
        assert_eq!(map.get("alpha"), Some(&4));
    }

    #[test]
    fn rejects_non_ascii_before_mutating_original_text() {
        let original = String::from("AbÉ");
        assert_eq!(
            AsciiFoldedKey::try_from(original.clone()),
            Err(NonAsciiKey { original, index: 2 })
        );
    }
}
