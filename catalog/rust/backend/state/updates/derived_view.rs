//! A cached value derived from a versioned source, rebuilt only on change.

use std::marker::PhantomData;

/// Caches a view transformed from a source value `S` into `V`.
///
/// Callers stamp their source with a version that changes whenever the
/// source changes. [`DerivedView::refresh`] rebuilds the view only when
/// the supplied version differs from the version the cached view was
/// built from, so an expensive transform runs once per source change
/// rather than once per read. Trusting the version is the caller's
/// contract: if the source changes without its version changing, the
/// stale view is served until [`DerivedView::invalidate`] forces a
/// rebuild.
///
/// ```
/// use app_components::derived_view::DerivedView;
/// let source = vec![1, 2, 3];
/// let mut view: DerivedView<Vec<u64>, u64> = DerivedView::new();
/// assert!(view.refresh(1, &source, |items| items.iter().sum()));
/// assert_eq!(view.view(), Some(&6));
/// assert!(!view.refresh(1, &source, |items| items.iter().sum()));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct DerivedView<S, V> {
    view: Option<V>,
    source_version: u64,
    valid: bool,
    source: PhantomData<S>,
}

impl<S, V> Default for DerivedView<S, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<S, V> DerivedView<S, V> {
    /// Creates an empty view; the first refresh always rebuilds.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            view: None,
            source_version: 0,
            valid: false,
            source: PhantomData,
        }
    }

    /// Rebuilds from `source` when stale, returning whether it rebuilt.
    ///
    /// The view is stale when nothing valid is cached or when
    /// `source_version` differs from the cached version. `transform`
    /// is not called while the cached view is fresh.
    pub fn refresh(
        &mut self,
        source_version: u64,
        source: &S,
        transform: impl FnOnce(&S) -> V,
    ) -> bool {
        if self.valid && source_version == self.source_version {
            return false;
        }
        self.view = Some(transform(source));
        self.source_version = source_version;
        self.valid = true;
        true
    }

    /// Returns the cached view, or `None` before the first rebuild.
    #[must_use]
    pub const fn view(&self) -> Option<&V> {
        self.view.as_ref()
    }

    /// Returns the source version the cached view was built from.
    #[must_use]
    pub const fn source_version(&self) -> u64 {
        self.source_version
    }

    /// Drops the cached view so the next refresh rebuilds at any version.
    pub fn invalidate(&mut self) {
        self.view = None;
        self.valid = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn first_refresh_always_rebuilds_even_at_version_zero() {
        let mut view: DerivedView<u64, u64> = DerivedView::new();
        assert_eq!(view.view(), None);
        assert!(view.refresh(0, &7, |source| source.saturating_mul(2)));
        assert_eq!(view.view(), Some(&14));
        assert_eq!(view.source_version(), 0);
    }

    #[test]
    fn fresh_refresh_skips_the_transform() {
        let calls = Cell::new(0_u64);
        let mut view: DerivedView<u64, u64> = DerivedView::new();
        assert!(view.refresh(3, &5, |source| {
            calls.set(calls.get().saturating_add(1));
            *source
        }));
        assert!(!view.refresh(3, &9, |source| {
            calls.set(calls.get().saturating_add(1));
            *source
        }));
        assert_eq!(calls.get(), 1);
        assert_eq!(view.view(), Some(&5));
    }

    #[test]
    fn version_change_rebuilds_and_records_the_version() {
        let mut view: DerivedView<String, usize> = DerivedView::new();
        let source = String::from("abcd");
        assert!(view.refresh(1, &source, String::len));
        assert_eq!(view.view(), Some(&4));
        let longer = String::from("abcdef");
        assert!(view.refresh(2, &longer, String::len));
        assert_eq!(view.view(), Some(&6));
        assert_eq!(view.source_version(), 2);
    }

    #[test]
    fn invalidate_forces_rebuild_at_the_same_version() {
        let mut view: DerivedView<u64, u64> = DerivedView::new();
        assert!(view.refresh(4, &10, |source| *source));
        view.invalidate();
        assert_eq!(view.view(), None);
        assert!(view.refresh(4, &20, |source| *source));
        assert_eq!(view.view(), Some(&20));
        assert_eq!(view.source_version(), 4);
    }

    #[test]
    fn older_version_still_counts_as_a_change() {
        let mut view: DerivedView<u64, u64> = DerivedView::new();
        assert!(view.refresh(9, &1, |source| *source));
        assert!(view.refresh(2, &2, |source| *source));
        assert_eq!(view.view(), Some(&2));
        assert_eq!(view.source_version(), 2);
    }

    #[test]
    fn default_matches_a_fresh_empty_view() {
        let view: DerivedView<u64, u64> = DerivedView::default();
        assert_eq!(view.view(), None);
        assert_eq!(view.source_version(), 0);
    }
}
