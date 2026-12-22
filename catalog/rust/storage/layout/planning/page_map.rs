//! Map logical pages onto a fixed pool of physical pages, reusing freed pages first.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt;

/// The configured physical page count was zero.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ZeroPageCount;

impl fmt::Display for ZeroPageCount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("page count must be positive")
    }
}

impl Error for ZeroPageCount {}

/// A logical page could not be allocated a physical page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PageMapError {
    /// The logical page is already mapped.
    AlreadyMapped {
        /// The logical page that was allocated twice.
        logical: u32,
        /// The physical page it already maps to.
        physical: u32,
    },
    /// Every physical page is currently mapped.
    OutOfPages,
}

impl fmt::Display for PageMapError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyMapped { logical, physical } => write!(
                formatter,
                "logical page {logical} already maps to physical page {physical}"
            ),
            Self::OutOfPages => formatter.write_str("no physical pages remain"),
        }
    }
}

impl Error for PageMapError {}

/// A logical-to-physical page table over physical page ids `0..page_count`.
///
/// Allocation reuses the lowest freed physical id before handing out a fresh one,
/// so reuse is deterministic. Logical page ids are unbounded; only the physical
/// pool is fixed at construction.
///
/// ```
/// use app_components::page_map::PageMap;
/// let mut pages = PageMap::new(2)?;
/// assert_eq!(pages.allocate(10)?, 0);
/// assert_eq!(pages.allocate(20)?, 1);
/// assert_eq!(pages.free(10), Some(0));
/// assert_eq!(pages.allocate(30)?, 0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct PageMap {
    page_count: u32,
    next_fresh: u32,
    free: BTreeSet<u32>,
    mapped: BTreeMap<u32, u32>,
}

impl PageMap {
    /// Creates a map over physical page ids `0..page_count`, all initially free.
    ///
    /// # Errors
    ///
    /// Returns [`ZeroPageCount`] when `page_count` is zero.
    pub fn new(page_count: u32) -> Result<Self, ZeroPageCount> {
        if page_count == 0 {
            return Err(ZeroPageCount);
        }
        Ok(Self {
            page_count,
            next_fresh: 0,
            free: BTreeSet::new(),
            mapped: BTreeMap::new(),
        })
    }

    /// Maps `logical` to the lowest freed physical page, else the next fresh one,
    /// and returns the physical page id.
    ///
    /// # Errors
    ///
    /// Returns [`PageMapError::AlreadyMapped`] when `logical` is already mapped
    /// and [`PageMapError::OutOfPages`] when the physical pool is exhausted.
    pub fn allocate(&mut self, logical: u32) -> Result<u32, PageMapError> {
        if let Some(&physical) = self.mapped.get(&logical) {
            return Err(PageMapError::AlreadyMapped { logical, physical });
        }
        let physical = if let Some(reused) = self.free.pop_first() {
            reused
        } else if self.next_fresh < self.page_count {
            let fresh = self.next_fresh;
            self.next_fresh = self.next_fresh.saturating_add(1);
            fresh
        } else {
            return Err(PageMapError::OutOfPages);
        };
        self.mapped.insert(logical, physical);
        Ok(physical)
    }

    /// Unmaps `logical`, returning its physical page to the free pool.
    ///
    /// Returns `None` when `logical` was not mapped.
    pub fn free(&mut self, logical: u32) -> Option<u32> {
        let physical = self.mapped.remove(&logical)?;
        self.free.insert(physical);
        Some(physical)
    }

    /// Returns the physical page `logical` maps to, if it is mapped.
    #[must_use]
    pub fn translate(&self, logical: u32) -> Option<u32> {
        self.mapped.get(&logical).copied()
    }

    /// Returns how many logical pages are currently mapped.
    #[must_use]
    pub fn mapped_count(&self) -> usize {
        self.mapped.len()
    }

    /// Returns how many physical pages can still be allocated.
    #[must_use]
    pub fn free_count(&self) -> usize {
        let fresh =
            usize::try_from(self.page_count.saturating_sub(self.next_fresh)).unwrap_or(usize::MAX);
        fresh.saturating_add(self.free.len())
    }

    /// Returns the total number of physical pages in the pool.
    #[must_use]
    pub const fn page_count(&self) -> u32 {
        self.page_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_page_count_is_rejected() {
        assert!(matches!(PageMap::new(0), Err(ZeroPageCount)));
        assert_eq!(ZeroPageCount.to_string(), "page count must be positive");
    }

    #[test]
    fn fresh_pages_are_allocated_in_ascending_order() {
        let mut pages = PageMap::new(3).expect("valid page count");
        assert_eq!(pages.allocate(10), Ok(0));
        assert_eq!(pages.allocate(20), Ok(1));
        assert_eq!(pages.translate(10), Some(0));
        assert_eq!(pages.translate(20), Some(1));
        assert_eq!(pages.translate(30), None);
        assert_eq!(pages.mapped_count(), 2);
        assert_eq!(pages.free_count(), 1);
        assert_eq!(pages.page_count(), 3);
    }

    #[test]
    fn freed_pages_are_reused_lowest_first_before_fresh_pages() {
        let mut pages = PageMap::new(4).expect("valid page count");
        assert_eq!(pages.allocate(1), Ok(0));
        assert_eq!(pages.allocate(2), Ok(1));
        assert_eq!(pages.allocate(3), Ok(2));
        assert_eq!(pages.free(3), Some(2));
        assert_eq!(pages.free(1), Some(0));
        assert_eq!(pages.free_count(), 3);
        assert_eq!(pages.allocate(4), Ok(0));
        assert_eq!(pages.allocate(5), Ok(2));
        assert_eq!(pages.allocate(6), Ok(3));
        assert_eq!(pages.mapped_count(), 4);
        assert_eq!(pages.free_count(), 0);
    }

    #[test]
    fn exhaustion_reports_out_of_pages_until_one_is_freed() {
        let mut pages = PageMap::new(1).expect("valid page count");
        assert_eq!(pages.allocate(7), Ok(0));
        assert_eq!(pages.allocate(8), Err(PageMapError::OutOfPages));
        assert_eq!(
            PageMapError::OutOfPages.to_string(),
            "no physical pages remain"
        );
        assert_eq!(pages.free(7), Some(0));
        assert_eq!(pages.allocate(8), Ok(0));
    }

    #[test]
    fn double_allocation_reports_the_existing_mapping() {
        let mut pages = PageMap::new(2).expect("valid page count");
        assert_eq!(pages.allocate(9), Ok(0));
        assert_eq!(
            pages.allocate(9),
            Err(PageMapError::AlreadyMapped {
                logical: 9,
                physical: 0
            })
        );
        assert_eq!(
            PageMapError::AlreadyMapped {
                logical: 9,
                physical: 0
            }
            .to_string(),
            "logical page 9 already maps to physical page 0"
        );
        assert_eq!(pages.mapped_count(), 1);
    }

    #[test]
    fn freeing_an_unknown_or_freed_page_returns_none() {
        let mut pages = PageMap::new(2).expect("valid page count");
        assert_eq!(pages.free(42), None);
        assert_eq!(pages.allocate(42), Ok(0));
        assert_eq!(pages.free(42), Some(0));
        assert_eq!(pages.free(42), None);
        assert_eq!(pages.translate(42), None);
        assert_eq!(pages.mapped_count(), 0);
        assert_eq!(pages.free_count(), 2);
    }
}
