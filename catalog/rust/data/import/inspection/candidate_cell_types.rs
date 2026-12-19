//! Inspect exact type candidates against sample cells.

use crate::parse_cell::{CellType, parse_cell};
/// Evidence from a sample of raw cells.
#[derive(Debug, PartialEq, Eq)]
pub struct TypeCandidates {
    /// Count of nonempty observed cells.
    pub populated: usize,
    /// Count of absent or empty cells.
    pub missing: usize,
    /// Candidate types parsing every nonempty value, in supplied order.
    pub compatible: Vec<CellType>,
}
/// Compares types using exact parser semantics; empty samples supply no type evidence.
#[must_use]
pub fn candidate_cell_types(samples: &[Option<&str>], candidates: &[CellType]) -> TypeCandidates {
    let present: Vec<_> = samples
        .iter()
        .flatten()
        .copied()
        .filter(|text| !text.is_empty())
        .collect();
    let compatible = if present.is_empty() {
        Vec::new()
    } else {
        candidates
            .iter()
            .copied()
            .filter(|&kind| {
                present
                    .iter()
                    .all(|text| parse_cell(Some(text), kind, false).is_ok())
            })
            .collect()
    };
    TypeCandidates {
        populated: present.len(),
        missing: samples.len().saturating_sub(present.len()),
        compatible,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_only_types_that_accept_every_populated_value() {
        assert_eq!(
            candidate_cell_types(
                &[Some("1"), None, Some("-2")],
                &[CellType::Unsigned, CellType::Integer, CellType::Text]
            ),
            TypeCandidates {
                populated: 2,
                missing: 1,
                compatible: vec![CellType::Integer, CellType::Text]
            }
        );
    }

    #[test]
    fn empty_cells_give_no_type_evidence() {
        assert_eq!(
            candidate_cell_types(&[None, Some("")], &[CellType::Integer]),
            TypeCandidates {
                populated: 0,
                missing: 2,
                compatible: vec![]
            }
        );
    }

    #[test]
    fn invalid_scale_is_not_a_candidate() {
        assert_eq!(
            candidate_cell_types(&[Some("1")], &[CellType::Decimal(39)]).compatible,
            Vec::<CellType>::new()
        );
    }
}
