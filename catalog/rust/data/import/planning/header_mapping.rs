//! Plans exact column mapping with aliases and optional fields.

use crate::header_index::HeaderIndex;
use std::collections::BTreeSet;

/// A requested output column.
#[derive(Clone, Copy, Debug)]
pub struct HeaderRequest<'a> {
    /// Canonical output name.
    pub name: &'a str,
    /// Accepted alternate input names.
    pub aliases: &'a [&'a str],
    /// Whether an input column must exist.
    pub required: bool,
}

/// Policy on incoming columns outside the mapping.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UnknownColumns {
    /// Ignore unmapped columns.
    Ignore,
    /// Reject input containing any unmapped column.
    Reject,
}

/// Mapping construction or projection failure.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum HeaderMappingError {
    /// No requested output columns.
    Empty,
    /// Empty or repeated requested name.
    InvalidRequest(String),
    /// More than one candidate input column matched one requested name.
    Ambiguous(String),
    /// Two requested columns matched the same input column.
    SharedInput(usize),
    /// A required input column was absent.
    Missing(String),
    /// At least one input column was ignored under reject policy.
    Unknown,
    /// An incoming data row did not match the original header width.
    Width {
        /// Number of input header columns.
        expected: usize,
        /// Number of actual row fields.
        actual: usize,
    },
}

/// Validated projection from input columns to requested column order.
#[derive(Debug, Eq, PartialEq)]
pub struct HeaderMapping {
    input_width: usize,
    positions: Vec<Option<usize>>,
}

impl HeaderMapping {
    /// Resolves canonical names and aliases against a validated input header.
    ///
    /// # Errors
    ///
    /// Rejects ambiguous requests, shared input columns, missing required fields,
    /// empty requests and unexpected inputs under reject policy.
    pub fn new(
        index: &HeaderIndex,
        requests: &[HeaderRequest<'_>],
        unknown: UnknownColumns,
    ) -> Result<Self, HeaderMappingError> {
        if requests.is_empty() {
            return Err(HeaderMappingError::Empty);
        }
        let mut names = BTreeSet::new();
        let mut used = BTreeSet::new();
        let mut positions = Vec::new();
        for request in requests {
            if request.name.is_empty() || !names.insert(request.name) {
                return Err(HeaderMappingError::InvalidRequest(request.name.to_owned()));
            }
            let matches: BTreeSet<_> = std::iter::once(request.name)
                .chain(request.aliases.iter().copied())
                .filter_map(|name| index.column(name))
                .collect();
            if matches.len() > 1 {
                return Err(HeaderMappingError::Ambiguous(request.name.to_owned()));
            }
            let position = matches.first().copied();
            if let Some(position) = position {
                if !used.insert(position) {
                    return Err(HeaderMappingError::SharedInput(position));
                }
            } else if request.required {
                return Err(HeaderMappingError::Missing(request.name.to_owned()));
            }
            positions.push(position);
        }
        if unknown == UnknownColumns::Reject && used.len() != index.width() {
            return Err(HeaderMappingError::Unknown);
        }
        Ok(Self {
            input_width: index.width(),
            positions,
        })
    }

    /// Projects a row into output order, representing missing optional columns with `None`.
    ///
    /// # Errors
    ///
    /// Rejects short or long rows relative to the original header.
    pub fn project<'a, T>(&self, row: &'a [T]) -> Result<Vec<Option<&'a T>>, HeaderMappingError> {
        if row.len() != self.input_width {
            return Err(HeaderMappingError::Width {
                expected: self.input_width,
                actual: row.len(),
            });
        }
        Ok(self
            .positions
            .iter()
            .map(|position| position.and_then(|index| row.get(index)))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn requested_columns() -> [HeaderRequest<'static>; 3] {
        [
            HeaderRequest {
                name: "id",
                aliases: &[],
                required: true,
            },
            HeaderRequest {
                name: "name",
                aliases: &["surname"],
                required: true,
            },
            HeaderRequest {
                name: "note",
                aliases: &[],
                required: false,
            },
        ]
    }

    #[test]
    fn projects_requested_names_aliases_and_absent_optional_columns() {
        let header = HeaderIndex::new(&["surname", "id"]).expect("distinct nonempty header names");
        let requests = requested_columns();
        let mapping = HeaderMapping::new(&header, &requests, UnknownColumns::Reject)
            .expect("headers match requested names and aliases");
        assert_eq!(
            mapping.project(&["Smith", "123"]),
            Ok(vec![Some(&"123"), Some(&"Smith"), None])
        );
    }

    #[test]
    fn rejects_row_with_wrong_width() {
        let header = HeaderIndex::new(&["surname", "id"]).expect("distinct nonempty header names");
        let requests = requested_columns();
        let mapping = HeaderMapping::new(&header, &requests, UnknownColumns::Reject)
            .expect("headers match requested names and aliases");
        assert_eq!(
            mapping.project(&["Smith"]),
            Err(HeaderMappingError::Width {
                expected: 2,
                actual: 1
            })
        );
    }

    #[test]
    fn rejects_unknown_columns_and_ambiguous_aliases() {
        let header = HeaderIndex::new(&["surname", "id"]).expect("distinct nonempty header names");
        let requests = requested_columns();
        assert_eq!(
            HeaderMapping::new(&header, &requests[..1], UnknownColumns::Reject),
            Err(HeaderMappingError::Unknown)
        );
        let ambiguous =
            HeaderIndex::new(&["name", "surname", "id"]).expect("distinct nonempty header names");
        assert_eq!(
            HeaderMapping::new(&ambiguous, &requests, UnknownColumns::Ignore),
            Err(HeaderMappingError::Ambiguous("name".to_owned()))
        );
    }

    #[test]
    fn ignores_unknown_columns_when_requested() {
        let header = HeaderIndex::new(&["surname", "id"]).expect("distinct nonempty header names");
        let requests = requested_columns();
        assert_eq!(
            HeaderMapping::new(&header, &requests[2..], UnknownColumns::Ignore)
                .expect("headers match requested names and aliases")
                .project(&["Smith", "123"]),
            Ok(vec![None])
        );
    }
}
