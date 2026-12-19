//! Validate contiguous sections in a grouped report.

use std::{collections::BTreeSet, ops::Range};
/// Identifies contiguous groups in report order.
///
/// # Errors
/// Returns the first row position that reopens a completed group.
pub fn report_sections<T, K: Ord + Clone>(
    rows: &[T],
    mut key: impl FnMut(&T) -> K,
) -> Result<Vec<(K, Range<usize>)>, usize> {
    let mut sections: Vec<(K, Range<usize>)> = Vec::new();
    let mut seen = BTreeSet::new();
    for (index, row) in rows.iter().enumerate() {
        let group = key(row);
        let end = index.saturating_add(1);
        if let Some((_, range)) = sections
            .last_mut()
            .filter(|(previous, _)| *previous == group)
        {
            range.end = end;
        } else {
            if !seen.insert(group.clone()) {
                return Err(index);
            }
            sections.push((group, index..end));
        }
    }
    Ok(sections)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_section_order_and_half_open_boundaries() {
        assert_eq!(
            report_sections(&["west", "west", "east"], |r| *r),
            Ok(vec![("west", 0..2), ("east", 2..3)])
        );
    }

    #[test]
    fn rejects_reopened_section() {
        assert_eq!(report_sections(&["west", "east", "west"], |r| *r), Err(2));
    }

    #[test]
    fn empty_report_has_no_sections() {
        assert_eq!(report_sections(&[] as &[u8], |r| *r), Ok(vec![]));
    }
}
