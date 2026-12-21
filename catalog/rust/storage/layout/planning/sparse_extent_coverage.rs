//! Count occupied and unoccupied bytes in an ordered sparse file extent map.

/// Count occupied and unoccupied bytes in an ordered sparse file extent map.
///
/// Extents must be disjoint nonempty half-open ranges within the file.
#[must_use]
pub fn sparse_extent_coverage(
    file_size: u64,
    extents: &[std::ops::Range<u64>],
) -> Option<(u64, u64)> {
    let mut occupied = 0_u64;
    let mut previous_end = 0;
    for extent in extents {
        if extent.start < previous_end || extent.end > file_size || extent.start >= extent.end {
            return None;
        }
        occupied = occupied.checked_add(extent.end.checked_sub(extent.start)?)?;
        previous_end = extent.end;
    }
    Some((occupied, file_size.checked_sub(occupied)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_holes_and_occupied_regions() {
        assert_eq!(sparse_extent_coverage(20, &[1..5, 10..13]), Some((7, 13)));
    }

    #[test]
    fn rejects_overlapping_regions() {
        assert_eq!(sparse_extent_coverage(20, &[1..5, 4..8]), None);
    }
}
