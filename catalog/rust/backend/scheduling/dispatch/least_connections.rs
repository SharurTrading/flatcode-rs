//! Least-connections target selection with explicit connection permits.

use std::collections::HashMap;
use std::hash::Hash;

/// Proof of one in-flight connection counted by [`LeastConnections`].
///
/// Dropping a permit without passing it to
/// [`LeastConnections::end`] leaks its count permanently: the target keeps
/// looking busy. This mirrors bulkhead permits, where returning the permit
/// is the only release path.
#[derive(Debug, PartialEq, Eq)]
pub struct ConnectionPermit<K> {
    key: K,
}

impl<K> ConnectionPermit<K> {
    /// Returns the target this permit counts against.
    #[must_use]
    pub fn key(&self) -> &K {
        &self.key
    }
}

/// Picks the registered target with the fewest active connections.
///
/// Targets are registered once and keep that registration order: when
/// several targets share the lowest active count, the earliest registered
/// one wins, so selection is fully deterministic. Callers mark work with
/// [`begin`](LeastConnections::begin) (or the combined
/// [`pick_and_begin`](LeastConnections::pick_and_begin)) and return the
/// permit to [`end`](LeastConnections::end) when the work finishes.
///
/// ```
/// use app_components::least_connections::LeastConnections;
/// let mut targets = LeastConnections::new();
/// assert_eq!(targets.register("a"), Ok(()));
/// assert_eq!(targets.register("b"), Ok(()));
/// let permit = targets.pick_and_begin().expect("targets registered");
/// assert_eq!(permit.key(), &"a");
/// assert_eq!(targets.pick(), Some(&"b"));
/// assert!(targets.end(permit));
/// ```
#[derive(Debug)]
pub struct LeastConnections<K> {
    order: Vec<K>,
    active: HashMap<K, usize>,
}

impl<K: Eq + Hash + Clone> Default for LeastConnections<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> LeastConnections<K> {
    /// Creates a selector with no registered targets.
    #[must_use]
    pub fn new() -> Self {
        Self {
            order: Vec::new(),
            active: HashMap::new(),
        }
    }

    /// Registers a target with zero active connections.
    ///
    /// # Errors
    /// Returns the key unchanged when it is already registered.
    pub fn register(&mut self, key: K) -> Result<(), K> {
        if self.active.contains_key(&key) {
            return Err(key);
        }
        self.active.insert(key.clone(), 0);
        self.order.push(key);
        Ok(())
    }

    /// Returns the target with the fewest active connections.
    ///
    /// Ties go to the earliest registered target. Returns `None` when no
    /// target is registered. Picking does not change any count.
    #[must_use]
    pub fn pick(&self) -> Option<&K> {
        let mut best: Option<(&K, usize)> = None;
        for key in &self.order {
            let count = self.active.get(key).copied().unwrap_or(0);
            match best {
                Some((_, best_count)) if count >= best_count => {}
                _ => best = Some((key, count)),
            }
        }
        best.map(|(key, _)| key)
    }

    /// Counts one new connection against `key` and returns its permit.
    ///
    /// Returns `None` for an unregistered key. Counts saturate at
    /// `usize::MAX` rather than wrapping.
    pub fn begin(&mut self, key: &K) -> Option<ConnectionPermit<K>> {
        let count = self.active.get_mut(key)?;
        *count = count.saturating_add(1);
        Some(ConnectionPermit { key: key.clone() })
    }

    /// Picks the least busy target and counts a connection against it.
    ///
    /// Returns `None` when no target is registered.
    pub fn pick_and_begin(&mut self) -> Option<ConnectionPermit<K>> {
        let key = self.pick()?.clone();
        self.begin(&key)
    }

    /// Ends the connection a permit represents and decrements its target.
    ///
    /// Returns `false` when nothing was decremented, which cannot happen
    /// for a live permit unless its count was already drained by other means.
    pub fn end(&mut self, permit: ConnectionPermit<K>) -> bool {
        let ConnectionPermit { key } = permit;
        let Some(count) = self.active.get_mut(&key) else {
            return false;
        };
        if *count == 0 {
            return false;
        }
        *count = count.saturating_sub(1);
        true
    }

    /// Returns the active connection count for a target, if registered.
    #[must_use]
    pub fn active(&self, key: &K) -> Option<usize> {
        self.active.get(key).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_registration_returns_the_key() {
        let mut targets = targets();
        assert_eq!(targets.register("b"), Err("b"));
        assert_eq!(targets.active(&"b"), Some(0));
    }

    fn targets() -> LeastConnections<&'static str> {
        let mut targets = LeastConnections::new();
        targets.register("a").expect("first registration");
        targets.register("b").expect("first registration");
        targets.register("c").expect("first registration");
        targets
    }

    #[test]
    fn empty_selector_picks_and_begins_nothing() {
        let mut targets: LeastConnections<&str> = LeastConnections::default();
        assert_eq!(targets.pick(), None);
        assert!(targets.pick_and_begin().is_none());
        assert_eq!(targets.active(&"a"), None);
    }

    #[test]
    fn ties_go_to_the_earliest_registered_target() {
        let targets = targets();
        assert_eq!(targets.pick(), Some(&"a"));
        // Picking is read-only, so a second pick returns the same target.
        assert_eq!(targets.pick(), Some(&"a"));
    }

    #[test]
    fn pick_prefers_the_target_with_fewer_connections() {
        let mut targets = targets();
        targets.begin(&"a").expect("registered target");
        assert_eq!(targets.pick(), Some(&"b"));
        targets.begin(&"b").expect("registered target");
        assert_eq!(targets.pick(), Some(&"c"));
        targets.begin(&"c").expect("registered target");
        // All tied at one again, so registration order decides.
        assert_eq!(targets.pick(), Some(&"a"));
    }

    #[test]
    fn begin_on_an_unknown_key_returns_none() {
        let mut targets = targets();
        assert!(targets.begin(&"missing").is_none());
        assert_eq!(targets.active(&"missing"), None);
    }

    #[test]
    fn end_decrements_the_permits_target() {
        let mut targets = targets();
        let permit = targets.begin(&"b").expect("registered target");
        assert_eq!(permit.key(), &"b");
        assert_eq!(targets.active(&"b"), Some(1));
        assert!(targets.end(permit));
        assert_eq!(targets.active(&"b"), Some(0));
        assert_eq!(targets.pick(), Some(&"a"));
    }

    #[test]
    fn pick_and_begin_counts_the_picked_target() {
        let mut targets = targets();
        let first = targets.pick_and_begin().expect("targets registered");
        assert_eq!(first.key(), &"a");
        let second = targets.pick_and_begin().expect("targets registered");
        assert_eq!(second.key(), &"b");
        assert_eq!(targets.active(&"a"), Some(1));
        assert_eq!(targets.active(&"b"), Some(1));
        assert!(targets.end(first));
        assert!(targets.end(second));
    }

    #[test]
    fn dropped_permit_leaks_its_connection_count() {
        let mut targets = targets();
        {
            let permit = targets.begin(&"a").expect("registered target");
            assert_eq!(permit.key(), &"a");
            // The permit drops here without `end`, leaking its count.
        }
        assert_eq!(targets.active(&"a"), Some(1));
        assert_eq!(targets.pick(), Some(&"b"));
    }
}
