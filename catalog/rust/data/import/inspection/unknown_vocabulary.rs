//! Audit raw vocabulary spellings.

use crate::vocabulary_map::VocabularyMap;
/// Mapped values and unmapped raw source spellings by position.
#[derive(Debug, PartialEq, Eq)]
pub struct VocabularyAudit<'a, T> {
    /// Positions and canonical mapped values.
    pub known: Vec<(usize, &'a T)>,
    /// Positions and unrecognized source spellings.
    pub unknown: Vec<(usize, &'a str)>,
}
/// Records each known value or unknown source spelling without skipping cells.
#[must_use]
pub fn unknown_vocabulary<'a, T>(
    values: &[&'a str],
    map: &'a VocabularyMap<T>,
) -> VocabularyAudit<'a, T> {
    let mut audit = VocabularyAudit {
        known: Vec::new(),
        unknown: Vec::new(),
    };
    for (position, &text) in values.iter().enumerate() {
        match map.lookup(text) {
            Some(value) => audit.known.push((position, value)),
            None => audit.unknown.push((position, text)),
        }
    }
    audit
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_unknowns_in_original_positions() {
        let map = VocabularyMap::new(vec![("open".into(), 1)]).expect("unique alias");
        assert_eq!(
            unknown_vocabulary(&["open", "other", "", "open"], &map),
            VocabularyAudit {
                known: vec![(0, &1), (3, &1)],
                unknown: vec![(1, "other"), (2, "")]
            }
        );
    }

    #[test]
    fn empty_map_marks_all_values_unknown() {
        let map = VocabularyMap::<u8>::new(vec![]).expect("empty map");
        assert_eq!(
            unknown_vocabulary(&["x"], &map),
            VocabularyAudit {
                known: vec![],
                unknown: vec![(0, "x")]
            }
        );
    }

    #[test]
    fn empty_input_has_no_diagnostics() {
        let map = VocabularyMap::<u8>::new(vec![]).expect("empty map");
        assert_eq!(
            unknown_vocabulary(&[], &map),
            VocabularyAudit {
                known: vec![],
                unknown: vec![]
            }
        );
    }
}
