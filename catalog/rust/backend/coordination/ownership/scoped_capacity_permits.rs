//! Reserve capacity in a single-threaded owner through scoped non-cloneable permits.

use std::{cell::Cell, num::NonZeroUsize};

/// Requested reservation cannot fit the currently available capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CapacityExceeded {
    /// Requested units.
    pub requested: usize,
    /// Available units.
    pub available: usize,
}

/// Single-threaded capacity owner.
#[derive(Debug)]
pub struct ScopedCapacity {
    limit: usize,
    used: Cell<usize>,
}

/// Unique reservation released on normal destruction.
#[derive(Debug)]
pub struct ScopedPermit<'a> {
    owner: &'a ScopedCapacity,
    amount: NonZeroUsize,
}

impl ScopedCapacity {
    /// Create a capacity owner with no active reservations.
    #[must_use]
    pub const fn new(limit: usize) -> Self {
        Self {
            limit,
            used: Cell::new(0),
        }
    }

    /// Return available capacity.
    #[must_use]
    pub fn available(&self) -> usize {
        self.limit.saturating_sub(self.used.get())
    }

    /// Reserve capacity until the resulting permit is dropped.
    ///
    /// # Errors
    /// Rejects a reservation larger than available capacity.
    pub fn try_acquire(&self, amount: NonZeroUsize) -> Result<ScopedPermit<'_>, CapacityExceeded> {
        let available = self.available();
        if amount.get() > available {
            return Err(CapacityExceeded {
                requested: amount.get(),
                available,
            });
        }
        let Some(used) = self.used.get().checked_add(amount.get()) else {
            return Err(CapacityExceeded {
                requested: amount.get(),
                available,
            });
        };
        self.used.set(used);
        Ok(ScopedPermit {
            owner: self,
            amount,
        })
    }
}

impl ScopedPermit<'_> {
    /// Return the number of reserved units.
    #[must_use]
    pub const fn amount(&self) -> NonZeroUsize {
        self.amount
    }
}

impl Drop for ScopedPermit<'_> {
    fn drop(&mut self) {
        // Only successful acquisition creates a permit, and each permit has one owner.
        self.owner
            .used
            .set(self.owner.used.get().saturating_sub(self.amount.get()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holds_capacity_until_each_permit_is_dropped() {
        let owner = ScopedCapacity::new(3);
        let two = NonZeroUsize::new(2).expect("positive");
        let first = owner.try_acquire(two).expect("fits");
        assert_eq!(first.amount(), two);
        {
            let _second = owner.try_acquire(NonZeroUsize::MIN).expect("fits");
            assert_eq!(owner.available(), 0);
            assert_eq!(
                owner.try_acquire(NonZeroUsize::MIN).err(),
                Some(CapacityExceeded {
                    requested: 1,
                    available: 0
                })
            );
        }
        assert_eq!(owner.available(), 1);
        drop(first);
        assert_eq!(owner.available(), 3);
    }

    #[test]
    fn releases_permit_after_early_error_return() {
        fn fail(owner: &ScopedCapacity) -> Result<(), &'static str> {
            let _permit = owner
                .try_acquire(NonZeroUsize::MIN)
                .map_err(|_| "no capacity")?;
            Err("operation failed")
        }
        let owner = ScopedCapacity::new(1);
        assert_eq!(fail(&owner), Err("operation failed"));
        assert_eq!(owner.available(), 1);
    }
}
