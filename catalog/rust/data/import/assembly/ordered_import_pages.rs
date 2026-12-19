//! Contiguous import page verification and assembly.

use crate::import_row_numbers::import_row_numbers;
/// Invalid page coordinate or length.
#[derive(Debug, PartialEq, Eq)]
pub enum PageAssemblyError {
    /// Page does not start at the expected record.
    Position(usize),
    /// Page contains no records.
    Empty(usize),
    /// Page contains an unrepresentable record number.
    Overflow(usize),
}
/// Verifies contiguous pages and returns their rows in logical order.
///
/// # Errors
/// Rejects missing, overlapping, empty or overflowing pages.
pub fn ordered_import_pages<T>(
    start: u64,
    pages: &[(u64, Vec<T>)],
) -> Result<Vec<&T>, PageAssemblyError> {
    let mut expected = Some(start);
    let mut rows = Vec::new();
    for (page, (first, values)) in pages.iter().enumerate() {
        if Some(*first) != expected {
            return Err(PageAssemblyError::Position(page));
        }
        let numbered =
            import_row_numbers(*first, values).map_err(|_| PageAssemblyError::Overflow(page))?;
        let (last, _) = numbered.last().ok_or(PageAssemblyError::Empty(page))?;
        expected = last.checked_add(1);
        rows.extend(values);
    }
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assembles_contiguous_pages() {
        assert_eq!(
            ordered_import_pages(10, &[(10, vec!["a", "b"]), (12, vec!["c"])]),
            Ok(vec![&"a", &"b", &"c"])
        );
    }

    #[test]
    fn rejects_gap_overlap_and_empty_page() {
        for next in [9, 11] {
            assert_eq!(
                ordered_import_pages(9, &[(9, vec![1]), (next, vec![2])]),
                Err(PageAssemblyError::Position(1))
            );
        }
        assert_eq!(
            ordered_import_pages(9, &[(9, Vec::<u8>::new())]),
            Err(PageAssemblyError::Empty(0))
        );
    }

    #[test]
    fn permits_final_maximum_but_rejects_overflow() {
        assert_eq!(
            ordered_import_pages(u64::MAX, &[(u64::MAX, vec![1])]),
            Ok(vec![&1])
        );
        assert_eq!(
            ordered_import_pages(u64::MAX, &[(u64::MAX, vec![1, 2])]),
            Err(PageAssemblyError::Overflow(0))
        );
    }
}
