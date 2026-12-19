//! Reuse live shared objects by key without retaining them strongly.

use std::{
    collections::BTreeMap,
    rc::{Rc, Weak},
};

/// Failure to create an object, retaining the supplied key for retry.
#[derive(Debug, PartialEq, Eq)]
pub struct InternError<K, E> {
    /// Key requested by the caller.
    pub key: K,
    /// Error reported by the value constructor.
    pub cause: E,
}

/// A single-threaded interner of weakly held shared objects.
///
/// Equal keys must identify equivalent values. Key ordering must remain stable.
/// The caller owns the live objects through `Rc` handles and determines when to
/// prune keys associated with dropped values. The interner does not cap key
/// count or enforce immutability of values with interior mutability.
pub struct WeakInterner<K, V> {
    entries: BTreeMap<K, Weak<V>>,
}

impl<K, V> Default for WeakInterner<K, V> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
        }
    }
}

impl<K: Ord, V> WeakInterner<K, V> {
    /// Creates an empty interner.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Acquires a strong handle to a currently live value, without constructing
    /// one or modifying the interner.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<Rc<V>> {
        self.entries.get(key).and_then(Weak::upgrade)
    }

    /// Returns the existing live value for this key, or constructs a new one
    /// if no strong handle survives.
    ///
    /// # Errors
    /// Returns the key and constructor error without storing a new entry if
    /// construction fails.
    ///
    /// # Panics
    /// Panics from key comparison, the constructor or destructors propagate.
    pub fn intern<E>(
        &mut self,
        key: K,
        create: impl FnOnce(&K) -> Result<V, E>,
    ) -> Result<Rc<V>, InternError<K, E>> {
        if let Some(value) = self.get(&key) {
            return Ok(value);
        }

        let value = match create(&key) {
            Ok(value) => Rc::new(value),
            Err(cause) => return Err(InternError { key, cause }),
        };
        self.entries.insert(key, Rc::downgrade(&value));
        Ok(value)
    }

    /// Removes entries with no live strong handles and returns the number
    /// removed.
    pub fn prune(&mut self) -> usize {
        let before = self.entries.len();
        self.entries.retain(|_, value| value.strong_count() != 0);
        before.saturating_sub(self.entries.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn repeated_live_key_shares_one_object_without_rebuilding() {
        let mut interner = WeakInterner::new();
        let calls = Cell::new(0);
        let create = |key: &&str| {
            calls.set(calls.get() + 1);
            Ok::<_, ()>(format!("pattern: {key}"))
        };

        let daily = interner.intern("daily", create).expect("new daily pattern");
        let repeat = interner
            .intern("daily", create)
            .expect("existing daily pattern");
        let weekly = interner
            .intern("weekly", create)
            .expect("new weekly pattern");
        assert!(Rc::ptr_eq(&daily, &repeat));
        assert!(!Rc::ptr_eq(&daily, &weekly));
        assert_eq!(calls.get(), 2);
    }

    #[test]
    fn interner_does_not_keep_objects_alive_and_rebuilds_expired_keys() {
        let mut interner = WeakInterner::new();
        let calls = Cell::new(0);
        let create = |_: &&str| {
            calls.set(calls.get() + 1);
            Ok::<_, ()>(calls.get())
        };

        let value = interner.intern("report", create).expect("first object");
        let weak = Rc::downgrade(&value);
        assert_eq!(*value, 1);
        drop(value);

        assert!(weak.upgrade().is_none());
        assert!(interner.get(&"report").is_none());
        let replacement = interner.intern("report", create).expect("new object");
        assert_eq!(*replacement, 2);
        assert!(weak.upgrade().is_none());
    }

    #[test]
    fn prune_removes_only_entries_without_live_handles() {
        let mut interner = WeakInterner::new();
        let kept = interner
            .intern("active", |_| Ok::<_, ()>(7))
            .expect("active");
        let expired = interner
            .intern("inactive", |_| Ok::<_, ()>(8))
            .expect("inactive");
        drop(expired);

        assert_eq!(interner.prune(), 1);
        assert_eq!(interner.prune(), 0);
        assert!(Rc::ptr_eq(
            &kept,
            &interner.get(&"active").expect("retained")
        ));
        drop(kept);
        assert_eq!(interner.prune(), 1);
    }

    #[test]
    fn failed_construction_returns_key_and_does_not_store_new_value() {
        let mut interner = WeakInterner::new();
        let key = String::from("report");
        let allocation = key.as_ptr();

        let rejected = interner
            .intern(key, |_| Err("invalid format"))
            .expect_err("invalid");
        assert_eq!(rejected.key.as_ptr(), allocation);
        assert_eq!(rejected.cause, "invalid format");
        assert!(interner.get(&rejected.key).is_none());
        assert_eq!(interner.prune(), 0);

        let value = interner
            .intern(rejected.key, |key| Ok::<_, ()>(key.len()))
            .expect("retry");
        assert_eq!(*value, 6);
    }
}
