//! Thread-safe generation counter whose tokens go stale on the next generation.

use std::sync::atomic::{AtomicU64, Ordering};

/// A shared generation counter that mints superseding tokens.
///
/// This is the thread-safe counterpart of an `&mut`-guarded generation
/// counter: any thread may call [`begin`](SyncGenerationCell::begin) to
/// start a new generation, and work stamped with an older token can then
/// be rejected with [`is_current`](SyncGenerationCell::is_current).
///
/// Generations saturate at `u64::MAX` instead of wrapping. Once saturated,
/// `begin` keeps returning `u64::MAX`, so tokens stop being unique and
/// staleness can no longer be detected; reaching that point takes more
/// generations than a process can practically mint.
///
/// ```
/// use app_components::sync_generation_cell::SyncGenerationCell;
/// let cell = SyncGenerationCell::new();
/// let first = cell.begin();
/// assert!(cell.is_current(first));
/// let second = cell.begin();
/// assert!(!cell.is_current(first));
/// assert!(cell.is_current(second));
/// ```
#[derive(Debug)]
pub struct SyncGenerationCell {
    generation: AtomicU64,
}

impl Default for SyncGenerationCell {
    fn default() -> Self {
        Self::new()
    }
}

impl SyncGenerationCell {
    /// Creates a cell at generation zero, before any token is minted.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            generation: AtomicU64::new(0),
        }
    }

    /// Starts a new generation and returns its token.
    ///
    /// Tokens strictly increase and each successful call returns a value no
    /// earlier call returned, until the counter saturates at `u64::MAX`. A
    /// compare-and-swap loop performs the increment because `fetch_add`
    /// would wrap past `u64::MAX` instead of saturating.
    #[must_use]
    pub fn begin(&self) -> u64 {
        let mut current = self.generation.load(Ordering::Acquire);
        loop {
            let next = current.saturating_add(1);
            if next == current {
                return current;
            }
            match self.generation.compare_exchange_weak(
                current,
                next,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return next,
                Err(actual) => current = actual,
            }
        }
    }

    /// Returns the latest minted generation, or zero before the first `begin`.
    #[must_use]
    pub fn current(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    /// Returns whether `token` is still the latest generation.
    #[must_use]
    pub fn is_current(&self, token: u64) -> bool {
        self.current() == token
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn starts_at_generation_zero() {
        let cell = SyncGenerationCell::new();
        assert_eq!(cell.current(), 0);
        assert!(cell.is_current(0));
        assert_eq!(SyncGenerationCell::default().current(), 0);
    }

    #[test]
    fn begin_mints_increasing_tokens() {
        let cell = SyncGenerationCell::new();
        assert_eq!(cell.begin(), 1);
        assert_eq!(cell.begin(), 2);
        assert_eq!(cell.begin(), 3);
        assert_eq!(cell.current(), 3);
    }

    #[test]
    fn older_tokens_stop_being_current() {
        let cell = SyncGenerationCell::new();
        let first = cell.begin();
        assert!(cell.is_current(first));
        let second = cell.begin();
        assert!(!cell.is_current(first));
        assert!(cell.is_current(second));
        assert!(!cell.is_current(999));
    }

    #[test]
    fn generation_saturates_at_the_maximum() {
        let cell = SyncGenerationCell::new();
        cell.generation
            .store(u64::MAX.saturating_sub(1), Ordering::Release);
        assert_eq!(cell.begin(), u64::MAX);
        assert_eq!(cell.begin(), u64::MAX);
        assert_eq!(cell.current(), u64::MAX);
    }

    #[test]
    fn concurrent_begin_calls_mint_unique_tokens() {
        let cell = Arc::new(SyncGenerationCell::new());
        let spawn_minter = |cell: &Arc<SyncGenerationCell>| {
            let cell = Arc::clone(cell);
            thread::spawn(move || (0..50).map(|_| cell.begin()).collect::<Vec<u64>>())
        };
        let first = spawn_minter(&cell);
        let second = spawn_minter(&cell);
        let mut tokens: HashSet<u64> = HashSet::new();
        for minted in [
            first.join().expect("minter thread panicked"),
            second.join().expect("minter thread panicked"),
        ] {
            tokens.extend(minted);
        }
        assert_eq!(tokens.len(), 100);
        assert_eq!(cell.current(), 100);
    }
}
