//! Lease a fixed set of reusable objects with exclusive scoped access.

use std::cell::{RefCell, RefMut};

/// A single-threaded fixed pool of caller-provided objects.
///
/// An object is available whenever no live lease borrows it. The caller
/// defines object validity and any reset required before reuse. Contents
/// remain as the previous user left them; this pool does not run cleanup
/// callbacks. Forgetting a lease permanently borrows that slot.
pub struct ReusablePool<T> {
    slots: Vec<RefCell<T>>,
}

impl<T> ReusablePool<T> {
    /// Creates a pool by moving the supplied objects into distinct slots.
    pub fn new(items: impl IntoIterator<Item = T>) -> Self {
        Self {
            slots: items.into_iter().map(RefCell::new).collect(),
        }
    }

    /// Returns the fixed number of slots, including those in use.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    /// Returns the number of slots currently available for exclusive use.
    #[must_use]
    pub fn available(&self) -> usize {
        self.slots
            .iter()
            .filter(|slot| slot.try_borrow_mut().is_ok())
            .count()
    }

    /// Leases the first available object in initial slot order without waiting,
    /// or returns `None` if all slots are in use. Dropping the returned guard
    /// makes that slot available again.
    #[must_use]
    pub fn try_acquire(&self) -> Option<RefMut<'_, T>> {
        self.slots
            .iter()
            .find_map(|slot| slot.try_borrow_mut().ok())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_pool_has_no_objects_to_lease() {
        let pool = ReusablePool::<String>::new([]);
        assert_eq!((pool.capacity(), pool.available()), (0, 0));
        assert!(pool.try_acquire().is_none());
    }

    #[test]
    fn simultaneous_leases_are_distinct_and_capacity_is_restored_on_drop() {
        let pool = ReusablePool::new([String::from("first"), String::from("second")]);
        let mut first = pool.try_acquire().expect("first slot");
        let mut second = pool.try_acquire().expect("second slot");
        assert_eq!((first.as_str(), second.as_str()), ("first", "second"));
        assert_eq!((pool.capacity(), pool.available()), (2, 0));
        assert!(pool.try_acquire().is_none());

        first.push_str(" updated");
        second.clear();
        drop(first);

        let replacement = pool.try_acquire().expect("first slot released");
        assert_eq!(replacement.as_str(), "first updated");
        assert!(second.is_empty());
        assert_eq!(pool.available(), 0);
        drop(second);
        assert_eq!(pool.available(), 1);
        drop(replacement);
        assert_eq!(pool.available(), 2);
    }

    #[test]
    fn failed_operation_releases_lease_and_preserves_its_mutations() {
        fn format_report(pool: &ReusablePool<String>) -> Result<(), &'static str> {
            let mut buffer = pool.try_acquire().ok_or("pool full")?;
            buffer.push_str("partial report");
            Err("output unavailable")
        }

        let pool = ReusablePool::new([String::new()]);
        assert_eq!(format_report(&pool), Err("output unavailable"));
        let mut buffer = pool.try_acquire().expect("lease returned by error exit");
        assert_eq!(buffer.as_str(), "partial report");
        buffer.clear();
    }
}
