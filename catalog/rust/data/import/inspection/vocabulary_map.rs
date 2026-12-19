//! Exact vocabulary lookup with ambiguity detection.

use std::collections::BTreeMap;
/// Invalid configured alias.
#[derive(Debug, PartialEq, Eq)]
pub enum VocabularyError {
    /// Empty spelling.
    Empty,
    /// Repeated spelling.
    Duplicate(String),
}
/// Validated map of accepted source spellings.
#[derive(Debug)]
pub struct VocabularyMap<T> {
    aliases: BTreeMap<String, T>,
}
impl<T> VocabularyMap<T> {
    /// Constructs an exact alias map.
    ///
    /// # Errors
    /// Rejects empty or repeated spellings.
    pub fn new(aliases: Vec<(String, T)>) -> Result<Self, VocabularyError> {
        let mut mapping = BTreeMap::new();
        for (alias, value) in aliases {
            if alias.is_empty() {
                return Err(VocabularyError::Empty);
            }
            match mapping.entry(alias) {
                std::collections::btree_map::Entry::Vacant(entry) => {
                    entry.insert(value);
                }
                std::collections::btree_map::Entry::Occupied(entry) => {
                    return Err(VocabularyError::Duplicate(entry.key().clone()));
                }
            }
        }
        Ok(Self { aliases: mapping })
    }
    /// Resolves a spelling without case conversion or trimming.
    #[must_use]
    pub fn lookup(&self, alias: &str) -> Option<&T> {
        self.aliases.get(alias)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_distinct_spellings_to_one_value() {
        let map =
            VocabularyMap::new(vec![("open".into(), 1), ("O".into(), 1)]).expect("unique aliases");
        assert_eq!(map.lookup("O"), Some(&1));
        assert_eq!(map.lookup("open"), Some(&1));
        assert_eq!(map.lookup("Open"), None);
    }

    #[test]
    fn repeated_spelling_is_rejected_even_if_equal_value() {
        assert!(matches!(
            VocabularyMap::new(vec![("open".into(), 1), ("open".into(), 1)]),
            Err(VocabularyError::Duplicate(_))
        ));
    }

    #[test]
    fn empty_alias_rejected_but_empty_map_is_valid() {
        assert!(matches!(
            VocabularyMap::new(vec![(String::new(), 1)]),
            Err(VocabularyError::Empty)
        ));
        let empty = VocabularyMap::<u8>::new(vec![]).expect("empty map");
        assert_eq!(empty.lookup("x"), None);
    }
}
