//! Track free byte extents of a fixed-size region with best-fit allocation.

use std::error::Error;
use std::fmt;

/// Why freeing an extent was rejected; the map is left unchanged.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FreeError {
    /// The freed size was zero.
    ZeroSize,
    /// The freed range starts or ends outside the region.
    OutOfBounds,
    /// The freed range overlaps an extent that is already free (a double free).
    Overlap,
}

impl fmt::Display for FreeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroSize => formatter.write_str("cannot free a zero-size extent"),
            Self::OutOfBounds => formatter.write_str("freed extent is outside the region"),
            Self::Overlap => formatter.write_str("freed extent overlaps already-free space"),
        }
    }
}

impl Error for FreeError {}

/// The free extents of one region of `total_bytes`, kept sorted and coalesced.
///
/// Extents are `(offset, size)` pairs sorted by offset, never overlapping and
/// never adjacent: [`FreeSpaceMap::free`] merges a returned range with any
/// free neighbour it touches. Allocation is best-fit, choosing the smallest
/// extent that fits so large extents stay available; allocation always carves
/// from the start of the chosen extent.
///
/// ```
/// use app_components::free_space_map::FreeSpaceMap;
/// let mut map = FreeSpaceMap::new(100);
/// assert_eq!(map.allocate(30), Some(0));
/// assert_eq!(map.allocate(30), Some(30));
/// map.free(0, 30).expect("free the first extent");
/// assert_eq!(map.allocate(10), Some(0));
/// assert_eq!(map.free_bytes(), 60);
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct FreeSpaceMap {
    total_bytes: u64,
    extents: Vec<(u64, u64)>,
}

impl FreeSpaceMap {
    /// Creates a map whose whole region is free; zero makes an empty region.
    #[must_use]
    pub fn new(total_bytes: u64) -> Self {
        Self {
            total_bytes,
            extents: if total_bytes == 0 {
                Vec::new()
            } else {
                vec![(0, total_bytes)]
            },
        }
    }

    /// Allocates `size` bytes from the smallest extent that fits.
    ///
    /// Ties between equal-sized extents go to the lowest offset. A size of
    /// zero, or a size no single extent can hold, returns `None` and leaves
    /// the map unchanged.
    pub fn allocate(&mut self, size: u64) -> Option<u64> {
        if size == 0 {
            return None;
        }
        let mut best: Option<usize> = None;
        for (index, &(_, extent_size)) in self.extents.iter().enumerate() {
            if extent_size < size {
                continue;
            }
            let better = match best {
                None => true,
                Some(current) => extent_size < self.extents[current].1,
            };
            if better {
                best = Some(index);
            }
        }
        let index = best?;
        let (offset, extent_size) = self.extents[index];
        if extent_size == size {
            self.extents.remove(index);
        } else {
            self.extents[index] = (
                offset.saturating_add(size),
                extent_size.saturating_sub(size),
            );
        }
        Some(offset)
    }

    /// Returns `[offset, offset + size)` to the free extents, coalescing neighbours.
    ///
    /// # Errors
    ///
    /// Returns [`FreeError::ZeroSize`] for a zero size,
    /// [`FreeError::OutOfBounds`] when the range is not fully inside the
    /// region, and [`FreeError::Overlap`] when any byte is already free.
    pub fn free(&mut self, offset: u64, size: u64) -> Result<(), FreeError> {
        if size == 0 {
            return Err(FreeError::ZeroSize);
        }
        let Some(end) = offset.checked_add(size) else {
            return Err(FreeError::OutOfBounds);
        };
        if end > self.total_bytes {
            return Err(FreeError::OutOfBounds);
        }
        for &(extent_offset, extent_size) in &self.extents {
            let extent_end = extent_offset.saturating_add(extent_size);
            if extent_offset < end && offset < extent_end {
                return Err(FreeError::Overlap);
            }
        }
        self.extents.push((offset, size));
        self.extents
            .sort_unstable_by_key(|&(extent_offset, _)| extent_offset);
        let mut coalesced: Vec<(u64, u64)> = Vec::with_capacity(self.extents.len());
        for (extent_offset, extent_size) in self.extents.drain(..) {
            match coalesced.last_mut() {
                Some(last) if last.0.saturating_add(last.1) == extent_offset => {
                    last.1 = last.1.saturating_add(extent_size);
                }
                _ => coalesced.push((extent_offset, extent_size)),
            }
        }
        self.extents = coalesced;
        Ok(())
    }

    /// Returns the total size of the region.
    #[must_use]
    pub const fn total_bytes(&self) -> u64 {
        self.total_bytes
    }

    /// Returns the free extents as sorted `(offset, size)` pairs.
    #[must_use]
    pub fn extents(&self) -> &[(u64, u64)] {
        &self.extents
    }

    /// Returns how many separate free extents exist.
    #[must_use]
    pub fn extent_count(&self) -> usize {
        self.extents.len()
    }

    /// Returns the total number of free bytes.
    #[must_use]
    pub fn free_bytes(&self) -> u64 {
        self.extents
            .iter()
            .fold(0_u64, |total, &(_, size)| total.saturating_add(size))
    }

    /// Returns the total number of allocated bytes.
    #[must_use]
    pub fn allocated_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.free_bytes())
    }

    /// Returns the size of the largest free extent, or zero when none is free.
    #[must_use]
    pub fn largest_extent(&self) -> u64 {
        self.extents
            .iter()
            .map(|&(_, size)| size)
            .max()
            .unwrap_or(0)
    }

    /// Returns fragmentation in basis points: the share of free bytes outside
    /// the largest extent, so 0 is one whole extent and values near 10,000
    /// mean the free space is splintered. No free bytes reports 0.
    #[must_use]
    pub fn fragmentation_bp(&self) -> u32 {
        let free = self.free_bytes();
        if free == 0 {
            return 0;
        }
        let whole_bp = u128::from(self.largest_extent())
            .saturating_mul(10_000)
            .checked_div(u128::from(free))
            .unwrap_or(0);
        10_000_u32.saturating_sub(u32::try_from(whole_bp).unwrap_or(10_000))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_map_is_one_extent_and_zero_total_has_no_space() {
        let map = FreeSpaceMap::new(100);
        assert_eq!(map.extents(), [(0, 100)]);
        assert_eq!(map.free_bytes(), 100);
        assert_eq!(map.allocated_bytes(), 0);
        assert_eq!(map.largest_extent(), 100);
        assert_eq!(map.fragmentation_bp(), 0);
        let mut empty = FreeSpaceMap::new(0);
        assert_eq!(empty.extents(), []);
        assert_eq!(empty.allocate(1), None);
        assert_eq!(empty.free(0, 1), Err(FreeError::OutOfBounds));
    }

    #[test]
    fn allocate_carves_from_the_start_and_refuses_zero_or_too_big() {
        let mut map = FreeSpaceMap::new(50);
        assert_eq!(map.allocate(0), None);
        assert_eq!(map.allocate(51), None);
        assert_eq!(map.allocate(20), Some(0));
        assert_eq!(map.allocate(30), Some(20));
        assert_eq!(map.allocate(1), None);
        assert_eq!(map.free_bytes(), 0);
        assert_eq!(map.allocated_bytes(), 50);
        assert_eq!(map.fragmentation_bp(), 0);
    }

    #[test]
    fn best_fit_prefers_the_smallest_fitting_extent_then_lowest_offset() {
        let mut map = FreeSpaceMap::new(100);
        assert_eq!(map.allocate(20), Some(0));
        assert_eq!(map.allocate(40), Some(20));
        assert_eq!(map.allocate(40), Some(60));
        map.free(0, 20).expect("free small extent");
        map.free(60, 40).expect("free large extent");
        assert_eq!(map.extents(), [(0, 20), (60, 40)]);
        assert_eq!(map.allocate(15), Some(0));
        assert_eq!(map.allocate(5), Some(15));
        assert_eq!(map.allocate(25), Some(60));
    }

    #[test]
    fn free_coalesces_adjacent_extents_on_both_sides() {
        let mut map = FreeSpaceMap::new(90);
        assert_eq!(map.allocate(30), Some(0));
        assert_eq!(map.allocate(30), Some(30));
        assert_eq!(map.allocate(30), Some(60));
        map.free(60, 30).expect("free last");
        map.free(0, 30).expect("free first");
        assert_eq!(map.extent_count(), 2);
        map.free(30, 30).expect("free middle bridges both");
        assert_eq!(map.extents(), [(0, 90)]);
        assert_eq!(map.largest_extent(), 90);
        assert_eq!(map.fragmentation_bp(), 0);
    }

    #[test]
    fn free_rejects_zero_out_of_bounds_and_double_free_without_changes() {
        let mut map = FreeSpaceMap::new(10);
        assert_eq!(map.allocate(10), Some(0));
        assert_eq!(map.free(0, 0), Err(FreeError::ZeroSize));
        assert_eq!(map.free(5, 6), Err(FreeError::OutOfBounds));
        assert_eq!(map.free(u64::MAX, 1), Err(FreeError::OutOfBounds));
        map.free(0, 5).expect("free first half");
        assert_eq!(map.free(0, 5), Err(FreeError::Overlap));
        assert_eq!(map.free(4, 2), Err(FreeError::Overlap));
        assert_eq!(map.extents(), [(0, 5)]);
        assert_eq!(map.free(5, 5), Ok(()));
        assert_eq!(
            FreeError::Overlap.to_string(),
            "freed extent overlaps already-free space"
        );
    }

    #[test]
    fn fragmentation_counts_free_bytes_outside_the_largest_extent() {
        let mut map = FreeSpaceMap::new(100);
        assert_eq!(map.allocate(25), Some(0));
        assert_eq!(map.allocate(25), Some(25));
        assert_eq!(map.allocate(50), Some(50));
        map.free(0, 25).expect("free quarter");
        map.free(50, 50).expect("free half");
        assert_eq!(map.free_bytes(), 75);
        assert_eq!(map.largest_extent(), 50);
        // 25 of 75 free bytes sit outside the largest extent: one third.
        assert_eq!(map.fragmentation_bp(), 3_334);
        assert_eq!(map.total_bytes(), 100);
    }
}
