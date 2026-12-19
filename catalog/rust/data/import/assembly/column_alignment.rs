//! Name-based alignment of two complete schemas.

use crate::column_projection::{ColumnProjection, ProjectionError};
use crate::header_index::{HeaderIndex, HeaderIndexError};
/// Invalid source or destination schema or missing source column.
#[derive(Debug)]
pub enum AlignmentError {
    /// Header validation failed.
    Header(HeaderIndexError),
    /// Destination column could not be found.
    Missing(String),
    /// Projection validation failed.
    Projection(ProjectionError),
}
/// Reusable source-to-destination alignment.
#[derive(Debug)]
pub struct ColumnAlignment {
    projection: ColumnProjection,
    unused: Vec<usize>,
}
impl ColumnAlignment {
    /// Resolves destination columns against the source.
    ///
    /// # Errors
    /// Rejects empty schemas and duplicate, empty or missing column names.
    pub fn new(source: &[&str], destination: &[&str]) -> Result<Self, AlignmentError> {
        let index = HeaderIndex::new(source).map_err(AlignmentError::Header)?;
        HeaderIndex::new(destination).map_err(AlignmentError::Header)?;
        let positions = destination
            .iter()
            .map(|name| {
                index
                    .column(name)
                    .ok_or_else(|| AlignmentError::Missing((*name).to_owned()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        let unused = (0..source.len())
            .filter(|position| !positions.contains(position))
            .collect();
        let projection =
            ColumnProjection::new(source.len(), positions).map_err(AlignmentError::Projection)?;
        Ok(Self { projection, unused })
    }
    /// Reorders a row according to the destination schema.
    ///
    /// # Errors
    /// Rejects malformed source width.
    pub fn reorder<'a, T>(&self, row: &'a [T]) -> Result<Vec<&'a T>, ProjectionError> {
        self.projection.project(row)
    }
    /// Source positions that will not be included in the destination.
    #[must_use]
    pub fn unused_sources(&self) -> &[usize] {
        &self.unused
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_names_and_reports_unused_sources() {
        let plan = ColumnAlignment::new(&["price", "id", "note"], &["id", "price"])
            .expect("schemas align");
        assert_eq!(plan.reorder(&[9, 1, 0]), Ok(vec![&1, &9]));
        assert_eq!(plan.unused_sources(), &[2]);
    }

    #[test]
    fn missing_and_duplicate_columns_prevent_alignment() {
        assert!(matches!(
            ColumnAlignment::new(&["a"], &["b"]),
            Err(AlignmentError::Missing(_))
        ));
        assert!(matches!(
            ColumnAlignment::new(&["a"], &["a", "a"]),
            Err(AlignmentError::Header(_))
        ));
    }

    #[test]
    fn rejects_short_rows_after_alignment() {
        let plan = ColumnAlignment::new(&["a", "b"], &["a"]).expect("schemas align");
        assert_eq!(plan.reorder(&[1]), Err(ProjectionError::Width(1)));
    }
}
