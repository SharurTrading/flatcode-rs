//! Hold a value with a rollback that runs unless the guard is committed.

/// Owns a value and its rollback action until commit or drop.
///
/// While armed, dropping the guard runs the rollback with the current
/// value, including during unwinding. [`RollbackGuard::commit`] disarms
/// the guard and hands the value back. The rollback must not panic: a
/// panic during unwinding aborts the process. Forgetting the guard skips
/// the rollback.
///
/// ```
/// use app_components::rollback_guard::RollbackGuard;
/// let guard = RollbackGuard::new(String::from("draft"), |_value| {});
/// assert!(guard.is_armed());
/// let committed = guard.commit();
/// assert_eq!(committed, "draft");
/// ```
#[must_use = "hold the guard until the work commits or is rolled back"]
pub struct RollbackGuard<T, F: FnOnce(T)> {
    value: Option<T>,
    rollback: Option<F>,
}

impl<T, F: FnOnce(T)> RollbackGuard<T, F> {
    /// Creates an armed guard for `value` with its `rollback` action.
    pub fn new(value: T, rollback: F) -> Self {
        Self {
            value: Some(value),
            rollback: Some(rollback),
        }
    }

    /// Returns the guarded value.
    #[must_use]
    pub fn value(&self) -> &T {
        match &self.value {
            Some(value) => value,
            None => consumed(),
        }
    }

    /// Returns the guarded value for mutation before commit or rollback.
    pub fn value_mut(&mut self) -> &mut T {
        match &mut self.value {
            Some(value) => value,
            None => consumed(),
        }
    }

    /// Returns whether dropping the guard would run the rollback.
    #[must_use]
    pub const fn is_armed(&self) -> bool {
        self.rollback.is_some()
    }

    /// Disarms the guard and returns the value without rolling back.
    pub fn commit(mut self) -> T {
        self.rollback.take();
        match self.value.take() {
            Some(value) => value,
            None => consumed(),
        }
    }

    /// Runs the rollback now, exactly once.
    pub fn rollback_now(mut self) {
        self.run_rollback();
    }

    fn run_rollback(&mut self) {
        if let (Some(rollback), Some(value)) = (self.rollback.take(), self.value.take()) {
            rollback(value);
        }
    }
}

// Safe Rust can only move a value out of a type with `Drop` through an `Option`.
#[allow(
    clippy::disallowed_methods,
    reason = "only a consumed guard is empty, and nothing can call one"
)]
fn consumed() -> ! {
    std::process::abort()
}

impl<T, F: FnOnce(T)> Drop for RollbackGuard<T, F> {
    fn drop(&mut self) {
        self.run_rollback();
    }
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use super::*;

    #[test]
    fn drop_rolls_back_with_the_mutated_value() {
        let rolled_back = Rc::new(RefCell::new(Vec::new()));
        let recorded = Rc::clone(&rolled_back);
        {
            let mut guard = RollbackGuard::new(String::from("draft"), move |value| {
                recorded.borrow_mut().push(value);
            });
            guard.value_mut().push_str(" v2");
            assert_eq!(guard.value(), "draft v2");
        }
        assert_eq!(rolled_back.borrow().as_slice(), ["draft v2"]);
    }

    #[test]
    fn commit_returns_the_value_and_skips_rollback() {
        let calls = Rc::new(Cell::new(0_usize));
        let counted = Rc::clone(&calls);
        let guard = RollbackGuard::new(42_u32, move |_value| {
            counted.set(counted.get().saturating_add(1));
        });
        assert!(guard.is_armed());
        assert_eq!(guard.commit(), 42);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn rollback_now_runs_exactly_once() {
        let calls = Rc::new(Cell::new(0_usize));
        let counted = Rc::clone(&calls);
        let guard = RollbackGuard::new(String::from("x"), move |_value| {
            counted.set(counted.get().saturating_add(1));
        });
        guard.rollback_now();
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn drop_runs_rollback_exactly_once() {
        let calls = Rc::new(Cell::new(0_usize));
        let counted = Rc::clone(&calls);
        let guard = RollbackGuard::new(7_u32, move |value| {
            assert_eq!(value, 7);
            counted.set(counted.get().saturating_add(1));
        });
        drop(guard);
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn value_accessors_expose_the_guarded_value() {
        let mut guard = RollbackGuard::new(vec![1_u32], |_value| {});
        guard.value_mut().push(2);
        assert_eq!(guard.value(), &[1, 2]);
        assert_eq!(guard.commit(), vec![1, 2]);
    }
}
