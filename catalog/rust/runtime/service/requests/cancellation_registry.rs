//! Generation-checked cancellation tokens for in-flight requests.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

/// Proof of one registration of a request id.
///
/// Re-registering the same id mints a new generation, which makes
/// every earlier token for that id stale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CancelToken {
    request_id: u64,
    generation: u64,
}

impl CancelToken {
    /// Returns the request id this token was minted for.
    #[must_use]
    pub fn request_id(&self) -> u64 {
        self.request_id
    }

    /// Returns the registration generation, starting at 1 per id.
    #[must_use]
    pub fn generation(&self) -> u64 {
        self.generation
    }
}

/// Bookkeeping for one registered request id.
#[derive(Debug)]
struct Registration {
    generation: u64,
    cancelled: bool,
}

/// Tracks active requests and whether each current one is cancelled.
#[derive(Debug, Default)]
pub struct CancellationRegistry {
    registrations: HashMap<u64, Registration>,
}

impl CancellationRegistry {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a request id and mints its token.
    ///
    /// A new id starts at generation 1. Re-registering an active id
    /// bumps its generation and clears its cancelled flag.
    pub fn register(&mut self, request_id: u64) -> CancelToken {
        let registration = match self.registrations.entry(request_id) {
            Entry::Vacant(entry) => entry.insert(Registration {
                generation: 0,
                cancelled: false,
            }),
            Entry::Occupied(entry) => entry.into_mut(),
        };
        registration.generation = registration.generation.saturating_add(1);
        registration.cancelled = false;
        CancelToken {
            request_id,
            generation: registration.generation,
        }
    }

    /// Marks a registered request cancelled; unknown ids return false.
    ///
    /// Cancelling an already-cancelled registered id still returns true.
    pub fn cancel(&mut self, request_id: u64) -> bool {
        match self.registrations.get_mut(&request_id) {
            Some(registration) => {
                registration.cancelled = true;
                true
            }
            None => false,
        }
    }

    /// Returns whether the token is current and its request cancelled.
    ///
    /// Stale tokens and unknown ids read as not cancelled.
    #[must_use]
    pub fn is_cancelled(&self, token: &CancelToken) -> bool {
        self.registrations
            .get(&token.request_id)
            .is_some_and(|r| r.generation == token.generation && r.cancelled)
    }

    /// Returns whether the token matches the id's current generation.
    #[must_use]
    pub fn is_current(&self, token: &CancelToken) -> bool {
        self.registrations
            .get(&token.request_id)
            .is_some_and(|r| r.generation == token.generation)
    }

    /// Removes a registration only when the token generation matches.
    pub fn finish(&mut self, token: &CancelToken) -> bool {
        if self.is_current(token) {
            self.registrations.remove(&token.request_id);
            true
        } else {
            false
        }
    }

    /// Returns how many request ids are currently registered.
    #[must_use]
    pub fn len(&self) -> usize {
        self.registrations.len()
    }

    /// Returns whether no request ids are registered.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.registrations.is_empty()
    }

    /// Returns how many registered requests are marked cancelled.
    #[must_use]
    pub fn cancelled_count(&self) -> usize {
        self.registrations
            .values()
            .filter(|registration| registration.cancelled)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_registration_mints_generation_one() {
        let mut registry = CancellationRegistry::new();
        let token = registry.register(42);
        assert_eq!(token.request_id(), 42);
        assert_eq!(token.generation(), 1);
        assert!(registry.is_current(&token));
        assert!(!registry.is_cancelled(&token));
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.cancelled_count(), 0);
    }

    #[test]
    fn cancel_marks_the_current_token_cancelled() {
        let mut registry = CancellationRegistry::new();
        let token = registry.register(7);
        assert!(registry.cancel(7));
        assert!(registry.is_cancelled(&token));
        assert!(registry.cancel(7));
        assert_eq!(registry.cancelled_count(), 1);
        assert!(!registry.cancel(8));
    }

    #[test]
    fn reregistering_bumps_generation_and_clears_cancellation() {
        let mut registry = CancellationRegistry::new();
        let first = registry.register(7);
        assert!(registry.cancel(7));
        assert!(registry.is_cancelled(&first));
        let second = registry.register(7);
        assert_eq!(second.generation(), 2);
        assert!(!registry.is_cancelled(&second));
        assert!(!registry.is_cancelled(&first));
        assert!(!registry.is_current(&first));
        assert!(registry.is_current(&second));
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.cancelled_count(), 0);
    }

    #[test]
    fn finish_removes_only_on_generation_match() {
        let mut registry = CancellationRegistry::new();
        let stale = registry.register(9);
        let current = registry.register(9);
        assert!(!registry.finish(&stale));
        assert!(registry.is_current(&current));
        assert_eq!(registry.len(), 1);
        assert!(registry.finish(&current));
        assert_eq!(registry.len(), 0);
        assert!(registry.is_empty());
        assert!(!registry.finish(&current));
    }

    #[test]
    fn finished_ids_no_longer_cancel_or_read_current() {
        let mut registry = CancellationRegistry::new();
        let token = registry.register(3);
        assert!(registry.finish(&token));
        assert!(!registry.cancel(3));
        assert!(!registry.is_current(&token));
        assert!(!registry.is_cancelled(&token));
        let fresh = registry.register(3);
        assert_eq!(fresh.generation(), 1);
        assert!(registry.is_current(&fresh));
    }

    #[test]
    fn counts_track_registrations_and_cancellations() {
        let mut registry = CancellationRegistry::new();
        let first = registry.register(1);
        let second = registry.register(2);
        assert_eq!(registry.len(), 2);
        assert!(registry.cancel(1));
        assert_eq!(registry.cancelled_count(), 1);
        assert!(registry.finish(&first));
        assert_eq!(registry.len(), 1);
        assert_eq!(registry.cancelled_count(), 0);
        assert!(registry.finish(&second));
        assert!(registry.is_empty());
    }

    #[test]
    fn ids_are_tracked_independently() {
        let mut registry = CancellationRegistry::new();
        let first = registry.register(1);
        let second = registry.register(2);
        assert!(registry.cancel(2));
        assert!(!registry.is_cancelled(&first));
        assert!(registry.is_cancelled(&second));
        let second_again = registry.register(2);
        assert_eq!(second_again.generation(), 2);
        assert_eq!(first.generation(), 1);
        assert!(registry.is_current(&first));
    }
}
