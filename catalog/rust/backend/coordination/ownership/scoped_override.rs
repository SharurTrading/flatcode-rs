//! Temporarily override a copyable setting and restore it on scope exit.

use std::ops::{Deref, DerefMut};

/// A temporary exclusive borrow that restores the saved setting when dropped.
///
/// Use for in-memory copyable values which may be overridden during an
/// operation. Restoration is synchronous and does not invoke caller code.
/// Forgetting the guard skips restoration, as does process termination without
/// unwinding.
#[must_use = "hold the override for the duration of the operation"]
pub struct ScopedOverride<'a, T: Copy> {
    target: &'a mut T,
    saved: T,
}

impl<'a, T: Copy> ScopedOverride<'a, T> {
    /// Replaces the current setting with the temporary value.
    pub fn new(target: &'a mut T, temporary: T) -> Self {
        let saved = std::mem::replace(target, temporary);
        Self { target, saved }
    }
}

impl<T: Copy> Deref for ScopedOverride<'_, T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        self.target
    }
}

impl<T: Copy> DerefMut for ScopedOverride<'_, T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.target
    }
}

impl<T: Copy> Drop for ScopedOverride<'_, T> {
    fn drop(&mut self) {
        *self.target = self.saved;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    enum OutputMode {
        Compact,
        Detailed,
        Silent,
    }

    #[test]
    fn restores_original_even_when_temporary_value_changes() {
        let mut mode = OutputMode::Compact;
        {
            let mut temporary = ScopedOverride::new(&mut mode, OutputMode::Detailed);
            assert_eq!(*temporary, OutputMode::Detailed);
            *temporary = OutputMode::Silent;
        }
        assert_eq!(mode, OutputMode::Compact);
    }

    #[test]
    fn nested_overrides_restore_each_surrounding_value_in_order() {
        let mut mode = OutputMode::Compact;
        {
            let mut outer = ScopedOverride::new(&mut mode, OutputMode::Detailed);
            {
                let inner = ScopedOverride::new(&mut *outer, OutputMode::Silent);
                assert_eq!(*inner, OutputMode::Silent);
            }
            assert_eq!(*outer, OutputMode::Detailed);
        }
        assert_eq!(mode, OutputMode::Compact);
    }

    #[test]
    fn early_error_return_restores_mode() {
        fn render(mode: &mut OutputMode) -> Result<(), &'static str> {
            let temporary = ScopedOverride::new(mode, OutputMode::Detailed);
            assert_eq!(*temporary, OutputMode::Detailed);
            Err("render failed")
        }

        let mut mode = OutputMode::Compact;
        assert_eq!(render(&mut mode), Err("render failed"));
        assert_eq!(mode, OutputMode::Compact);
    }
}
