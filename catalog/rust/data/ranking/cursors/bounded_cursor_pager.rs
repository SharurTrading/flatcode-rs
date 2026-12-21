//! Advance an opaque cursor through bounded pages while detecting repeated cursors and preserving the last validated position.

/// Owned page supplied by a fetch operation.
#[derive(Debug, PartialEq, Eq)]
pub struct CursorPage<K, T> {
    /// Ordered page contents.
    pub items: Vec<T>,
    /// Next cursor, or absence at clean end of pagination.
    pub next: Option<K>,
}

/// Why the next page could not be accepted.
#[derive(Debug, PartialEq, Eq)]
pub enum PagerError<K, T, E> {
    /// Allowed page count has been exhausted before completion.
    PageBudget,
    /// Caller fetch failed.
    Fetch(E),
    /// The fetched page exceeded the per-page item limit.
    Oversized(CursorPage<K, T>),
    /// The next cursor repeats a current or previously visited cursor.
    RepeatedCursor(CursorPage<K, T>),
    /// Cursor history allocation failed.
    Capacity(CursorPage<K, T>),
}

/// Explicit state for traversing a limited opaque-cursor sequence.
///
/// Cursor equality must remain stable, and fetch callbacks must leave the borrowed cursor unchanged.
pub struct BoundedCursorPager<K> {
    cursor: Option<K>,
    history: Vec<K>,
    remaining_pages: usize,
    max_page_items: usize,
    complete: bool,
}

impl<K: Eq> BoundedCursorPager<K> {
    /// Begin at a missing initial cursor without preallocating history.
    #[must_use]
    pub const fn new(max_pages: usize, max_page_items: usize) -> Self {
        Self {
            cursor: None,
            history: Vec::new(),
            remaining_pages: max_pages,
            max_page_items,
            complete: false,
        }
    }

    /// Borrow the cursor that the next fetch must use.
    #[must_use]
    pub const fn cursor(&self) -> Option<&K> {
        self.cursor.as_ref()
    }

    /// Report whether an accepted page declared clean completion.
    #[must_use]
    pub const fn is_complete(&self) -> bool {
        self.complete
    }

    /// Fetch and validate one page before advancing the cursor.
    ///
    /// # Errors
    /// Reports exhausted page allowance, fetch failure, repeated cursor, oversized page or history allocation failure.
    /// Fetched malformed input is retained in the relevant error.
    pub fn next_page<T, E>(
        &mut self,
        fetch: impl FnOnce(Option<&K>) -> Result<CursorPage<K, T>, E>,
    ) -> Result<Option<Vec<T>>, PagerError<K, T, E>> {
        if self.complete {
            return Ok(None);
        }
        if self.remaining_pages == 0 {
            return Err(PagerError::PageBudget);
        }
        let page = fetch(self.cursor.as_ref()).map_err(PagerError::Fetch)?;
        if page.items.len() > self.max_page_items {
            return Err(PagerError::Oversized(page));
        }
        if let Some(next) = &page.next
            && (self.cursor.as_ref() == Some(next) || self.history.contains(next))
        {
            return Err(PagerError::RepeatedCursor(page));
        }
        if self.cursor.is_some() && self.history.try_reserve(1).is_err() {
            return Err(PagerError::Capacity(page));
        }
        if let Some(previous) = std::mem::replace(&mut self.cursor, page.next) {
            self.history.push(previous);
        }
        self.complete = self.cursor.is_none();
        self.remaining_pages = self.remaining_pages.saturating_sub(1);
        Ok(Some(page.items))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_through_empty_page_and_terminal_page() {
        let mut pager = BoundedCursorPager::<u8>::new(2, 3);
        assert_eq!(
            pager.next_page(|cursor| {
                assert_eq!(cursor, None);
                Ok::<_, ()>(CursorPage::<u8, u8> {
                    items: vec![],
                    next: Some(7),
                })
            }),
            Ok(Some(vec![]))
        );
        assert!(!pager.is_complete());
        assert_eq!(pager.cursor(), Some(&7));
        assert_eq!(
            pager.next_page(|cursor| {
                assert_eq!(cursor, Some(&7));
                Ok::<_, ()>(CursorPage {
                    items: vec![1, 2],
                    next: None,
                })
            }),
            Ok(Some(vec![1, 2]))
        );
        assert!(pager.is_complete());
        assert_eq!(
            pager.next_page(|_| panic!("complete must not fetch")),
            Ok::<Option<Vec<u8>>, PagerError<u8, u8, ()>>(None)
        );
    }

    #[test]
    fn rejects_repeated_cursor_without_advancing_or_consuming_budget() {
        let mut pager = BoundedCursorPager::<u8>::new(2, 2);
        assert_eq!(
            pager.next_page(|_| Ok::<_, ()>(CursorPage {
                items: vec![1],
                next: Some(4)
            })),
            Ok(Some(vec![1]))
        );
        let error = pager.next_page(|_| {
            Ok::<_, ()>(CursorPage {
                items: vec![2],
                next: Some(4),
            })
        });
        assert_eq!(
            error,
            Err(PagerError::RepeatedCursor(CursorPage {
                items: vec![2],
                next: Some(4)
            }))
        );
        assert_eq!(pager.cursor(), Some(&4));
        assert_eq!(
            pager.next_page(|_| Ok::<_, ()>(CursorPage {
                items: vec![3],
                next: None
            })),
            Ok(Some(vec![3]))
        );
        assert!(pager.is_complete());
    }

    #[test]
    fn distinguishes_fetch_failure_oversized_page_and_exhaustion() {
        let mut pager = BoundedCursorPager::<u8>::new(1, 1);
        assert_eq!(
            pager.next_page::<u8, _>(|_| Err("offline")),
            Err(PagerError::Fetch("offline"))
        );
        assert_eq!(
            pager.next_page(|_| Ok::<_, ()>(CursorPage {
                items: vec![1, 2],
                next: Some(1)
            })),
            Err(PagerError::Oversized(CursorPage {
                items: vec![1, 2],
                next: Some(1)
            }))
        );
        assert_eq!(
            pager.next_page(|_| Ok::<_, ()>(CursorPage {
                items: vec![1],
                next: Some(1)
            })),
            Ok(Some(vec![1]))
        );
        assert_eq!(
            pager.next_page(|_| panic!("budget exhausted")),
            Err::<Option<Vec<u8>>, PagerError<u8, u8, ()>>(PagerError::PageBudget)
        );
    }
}
