//! Unique exact header names with column positions.

use std::collections::BTreeMap;

/// An invalid header definition.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HeaderIndexError {
    /// No columns were declared.
    Empty,
    /// Blank header at a zero-based position.
    Blank(usize),
    /// Header appeared more than once.
    Duplicate {
        /// Repeated header.
        name: String,
        /// First occurrence.
        first: usize,
        /// Repeated occurrence.
        repeated: usize,
    },
}

/// Validated exact header names with their original positions.
#[derive(Debug, Eq, PartialEq)]
pub struct HeaderIndex {
    columns: BTreeMap<String, usize>,
}

impl HeaderIndex {
    /// Builds an index from a nonempty list of nonempty, unique names.
    ///
    /// # Errors
    ///
    /// Rejects empty headers, empty names and duplicates. No trimming or folding.
    pub fn new(names: &[&str]) -> Result<Self, HeaderIndexError> {
        if names.is_empty() {
            return Err(HeaderIndexError::Empty);
        }
        let mut columns = BTreeMap::new();
        for (index, &name) in names.iter().enumerate() {
            if name.is_empty() {
                return Err(HeaderIndexError::Blank(index));
            }
            if let Some(&first) = columns.get(name) {
                return Err(HeaderIndexError::Duplicate {
                    name: name.to_owned(),
                    first,
                    repeated: index,
                });
            }
            columns.insert(name.to_owned(), index);
        }
        Ok(Self { columns })
    }

    /// Finds the zero-based position of an exact name.
    #[must_use]
    pub fn column(&self, name: &str) -> Option<usize> {
        self.columns.get(name).copied()
    }

    /// Returns the validated header width.
    #[must_use]
    pub fn width(&self) -> usize {
        self.columns.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_exact_column_names_in_original_order() {
        let header =
            HeaderIndex::new(&["b", "a", "A"]).expect("header names are nonempty and distinct");
        assert_eq!(header.column("a"), Some(1));
        assert_eq!(header.column("A"), Some(2));
        assert_eq!(header.column(" a"), None);
        assert_eq!(header.width(), 3);
    }

    #[test]
    fn rejects_empty_blank_and_duplicate_headers() {
        assert_eq!(HeaderIndex::new(&[]), Err(HeaderIndexError::Empty));
        assert_eq!(
            HeaderIndex::new(&["a", ""]),
            Err(HeaderIndexError::Blank(1))
        );
        assert_eq!(
            HeaderIndex::new(&["a", "b", "a"]),
            Err(HeaderIndexError::Duplicate {
                name: "a".to_owned(),
                first: 0,
                repeated: 2,
            })
        );
    }
}
