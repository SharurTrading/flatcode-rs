//! Diagnose header schema changes by exact name.

use crate::header_index::{HeaderIndex, HeaderIndexError};
/// Differences between expected and observed schemas.
#[derive(Debug, PartialEq, Eq)]
pub struct SchemaDrift<'a> {
    /// Missing expected names in expected order.
    pub missing: Vec<&'a str>,
    /// Added names in observed order.
    pub added: Vec<&'a str>,
    /// Common columns and their previous and current positions.
    pub moved: Vec<(&'a str, usize, usize)>,
}
/// Compares two validated schemas.
///
/// # Errors
/// Rejects empty schemas and empty or duplicate header names.
pub fn schema_drift<'a>(
    expected: &[&'a str],
    observed: &[&'a str],
) -> Result<SchemaDrift<'a>, HeaderIndexError> {
    let expected_index = HeaderIndex::new(expected)?;
    let observed_index = HeaderIndex::new(observed)?;
    let mut result = SchemaDrift {
        missing: Vec::new(),
        added: Vec::new(),
        moved: Vec::new(),
    };
    for (position, &name) in expected.iter().enumerate() {
        match observed_index.column(name) {
            None => result.missing.push(name),
            Some(new) if new != position => result.moved.push((name, position, new)),
            Some(_) => {}
        }
    }
    result.added.extend(
        observed
            .iter()
            .copied()
            .filter(|name| expected_index.column(name).is_none()),
    );
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_added_missing_and_moved() {
        assert_eq!(
            schema_drift(&["id", "cost", "note"], &["cost", "id", "new"]).expect("valid names"),
            SchemaDrift {
                missing: vec!["note"],
                added: vec!["new"],
                moved: vec![("id", 0, 1), ("cost", 1, 0)]
            }
        );
    }

    #[test]
    fn unchanged_schema_has_no_drift() {
        assert_eq!(
            schema_drift(&["id"], &["id"]).expect("valid schema"),
            SchemaDrift {
                missing: vec![],
                added: vec![],
                moved: vec![]
            }
        );
    }

    #[test]
    fn rejects_duplicate_observed_name() {
        assert!(schema_drift(&["id"], &["id", "id"]).is_err());
        assert_eq!(schema_drift(&["id"], &[]), Err(HeaderIndexError::Empty));
    }
}
