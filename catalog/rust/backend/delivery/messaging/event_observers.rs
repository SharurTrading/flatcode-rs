//! Ordered synchronous notification of individually registered observers.

use std::{collections::BTreeMap, fmt};

type Observer<'a, T, E> = Box<dyn FnMut(&T) -> Result<(), E> + 'a>;

/// Duplicate observer registration, retaining both rejected inputs.
pub struct DuplicateObserver<K, F> {
    /// Rejected observer identity.
    pub key: K,
    /// Rejected observer callback.
    pub callback: F,
}

impl<K, F> fmt::Debug for DuplicateObserver<K, F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DuplicateObserver")
            .finish_non_exhaustive()
    }
}

impl<K, F> fmt::Display for DuplicateObserver<K, F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("observer key already registered")
    }
}

impl<K, F> std::error::Error for DuplicateObserver<K, F> {}

/// Synchronous in-process event subscribers identified by unique keys.
///
/// Publication invokes callbacks directly, in ascending key order. Keys must
/// maintain stable ordering and subscribers may borrow state that outlives
/// the registry. The registry retains no event history or delivery queues.
/// Callbacks must not recursively borrow this registry to subscribe or publish.
pub struct EventObservers<'a, K, T: ?Sized, E> {
    observers: BTreeMap<K, Observer<'a, T, E>>,
}

impl<K, T: ?Sized, E> Default for EventObservers<'_, K, T, E> {
    fn default() -> Self {
        Self {
            observers: BTreeMap::new(),
        }
    }
}

impl<'a, K: Ord, T: ?Sized, E> EventObservers<'a, K, T, E> {
    /// Creates a registry with no observers.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a callback under a unique key.
    ///
    /// # Errors
    /// Returns the rejected key and callback if the key is already registered.
    /// The existing callback is unchanged.
    ///
    /// # Panics
    /// Propagates panics from caller-defined key comparisons.
    pub fn subscribe<F>(&mut self, key: K, callback: F) -> Result<(), DuplicateObserver<K, F>>
    where
        F: FnMut(&T) -> Result<(), E> + 'a,
    {
        if self.observers.contains_key(&key) {
            return Err(DuplicateObserver { key, callback });
        }
        self.observers.insert(key, Box::new(callback));
        Ok(())
    }

    /// Removes the identified callback, returning whether it existed.
    ///
    /// # Panics
    /// Propagates panics from caller-defined key comparisons or callback drops.
    pub fn unsubscribe(&mut self, key: &K) -> bool {
        self.observers.remove(key).is_some()
    }

    /// Invokes each currently registered callback once with the borrowed event.
    ///
    /// Returns every outcome, including errors, identified by subscriber in
    /// ascending key order. A returned callback error does not stop fanout.
    /// Registration remains unchanged.
    ///
    /// # Panics
    /// A panicking callback interrupts fanout and its panic propagates.
    pub fn publish(&mut self, event: &T) -> Vec<(&K, Result<(), E>)> {
        self.observers
            .iter_mut()
            .map(|(key, callback)| (key, callback(event)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn publication_invokes_all_observers_in_key_order_even_after_failure() {
        let deliveries = RefCell::new(Vec::new());
        let mut observers = EventObservers::<&str, str, &str>::new();
        observers
            .subscribe("view", |event| {
                deliveries.borrow_mut().push(format!("view:{event}"));
                Ok(())
            })
            .expect("subscribe view");
        observers
            .subscribe("audit", |event| {
                deliveries.borrow_mut().push(format!("audit:{event}"));
                Err("offline")
            })
            .expect("subscribe audit");

        assert_eq!(
            observers.publish("saved"),
            vec![(&"audit", Err("offline")), (&"view", Ok(()))]
        );
        assert_eq!(*deliveries.borrow(), ["audit:saved", "view:saved"]);
    }

    #[test]
    fn duplicates_retain_the_original_and_return_the_rejected_registration() {
        let mut observers = EventObservers::<String, str, &str>::new();
        observers
            .subscribe(String::from("audit"), |_| Ok(()))
            .expect("subscribe audit");
        let duplicate_key = String::from("audit");
        let original_allocation = duplicate_key.as_ptr();
        let duplicate = observers
            .subscribe(duplicate_key, |_| Err("offline"))
            .expect_err("reject duplicate");

        assert_eq!(duplicate.key, "audit");
        assert_eq!(duplicate.key.as_ptr(), original_allocation);
        assert_eq!(
            observers.publish("saved"),
            vec![(&String::from("audit"), Ok(()))]
        );

        observers
            .subscribe(String::from("backup"), duplicate.callback)
            .expect("subscribe backup");
        assert_eq!(
            observers.publish("saved"),
            vec![
                (&String::from("audit"), Ok(())),
                (&String::from("backup"), Err("offline"))
            ]
        );
    }

    #[test]
    fn unsubscribe_stops_future_notifications_and_missing_keys_are_reported() {
        let received = RefCell::new(Vec::new());
        let mut observers = EventObservers::<&str, str, ()>::new();
        observers
            .subscribe("view", |event| {
                received.borrow_mut().push(event.to_owned());
                Ok(())
            })
            .expect("subscribe view");
        assert_eq!(observers.publish("saved"), vec![(&"view", Ok(()))]);

        assert!(observers.unsubscribe(&"view"));
        assert!(!observers.unsubscribe(&"view"));
        assert_eq!(observers.publish("deleted"), vec![]);
        assert_eq!(*received.borrow(), ["saved"]);
    }

    #[test]
    fn late_observers_see_no_history_and_errors_leave_registrations_active() {
        let mut reject = true;
        let mut observers = EventObservers::<&str, str, &str>::new();
        assert_eq!(observers.publish("first"), vec![]);

        observers
            .subscribe("audit", move |_| {
                if std::mem::take(&mut reject) {
                    Err("offline")
                } else {
                    Ok(())
                }
            })
            .expect("subscribe audit");
        assert_eq!(
            observers.publish("second"),
            vec![(&"audit", Err("offline"))]
        );
        assert_eq!(observers.publish("third"), vec![(&"audit", Ok(()))]);
    }
}
