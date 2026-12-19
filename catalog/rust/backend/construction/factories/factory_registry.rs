//! Select caller-provided constructors at runtime by ordered keys.

use std::{collections::BTreeMap, fmt};

type Factory<'a, C, P, E> = Box<dyn Fn(&C) -> Result<P, E> + 'a>;

/// Duplicate registration returns both rejected inputs for recovery.
pub struct DuplicateFactory<K, F> {
    /// Rejected key.
    pub key: K,
    /// Rejected constructor.
    pub factory: F,
}

impl<K, F> fmt::Debug for DuplicateFactory<K, F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DuplicateFactory")
            .finish_non_exhaustive()
    }
}

impl<K, F> fmt::Display for DuplicateFactory<K, F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("factory key is already registered")
    }
}

impl<K, F> std::error::Error for DuplicateFactory<K, F> {}

/// Failure to select or invoke a constructor.
#[derive(Debug, PartialEq, Eq)]
pub enum ConstructionError<E> {
    /// No constructor is registered for the requested key.
    UnknownKey,
    /// The selected constructor returned an error.
    Failed(E),
}

/// A registry of heterogeneous synchronous constructors with one shared interface.
///
/// Key ordering must remain stable while keys are stored or queried. Constructors
/// may borrow state that outlives the registry. The caller defines all product
/// validation and side effects. The registry is single-threaded.
pub struct FactoryRegistry<'a, K, C: ?Sized, P, E> {
    factories: BTreeMap<K, Factory<'a, C, P, E>>,
}

impl<K, C: ?Sized, P, E> Default for FactoryRegistry<'_, K, C, P, E> {
    fn default() -> Self {
        Self {
            factories: BTreeMap::new(),
        }
    }
}

impl<'a, K: Ord, C: ?Sized, P, E> FactoryRegistry<'a, K, C, P, E> {
    /// Creates an empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a constructor without invoking it.
    ///
    /// # Errors
    /// Returns the key and constructor if the key already exists, leaving the
    /// original registration intact.
    ///
    /// # Panics
    /// Panics from caller-defined key comparisons propagate.
    pub fn register<F>(&mut self, key: K, factory: F) -> Result<(), DuplicateFactory<K, F>>
    where
        F: Fn(&C) -> Result<P, E> + 'a,
    {
        if self.factories.contains_key(&key) {
            return Err(DuplicateFactory { key, factory });
        }
        self.factories.insert(key, Box::new(factory));
        Ok(())
    }

    /// Checks whether a constructor is registered, without invoking it.
    #[must_use]
    pub fn contains_key(&self, key: &K) -> bool {
        self.factories.contains_key(key)
    }

    /// Invokes the selected constructor once with the borrowed configuration.
    ///
    /// # Errors
    /// Returns `UnknownKey` if the key is absent, or `Failed` with the
    /// constructor's error if it returns one.
    ///
    /// # Panics
    /// Panics from caller-defined key comparison or constructors propagate.
    pub fn create(&self, key: &K, config: &C) -> Result<P, ConstructionError<E>> {
        let factory = self
            .factories
            .get(key)
            .ok_or(ConstructionError::UnknownKey)?;
        factory(config).map_err(ConstructionError::Failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn default_registry_has_no_factories() {
        let registry = FactoryRegistry::<&str, (), (), ()>::default();
        assert!(!registry.contains_key(&"exporter"));
        assert_eq!(
            registry.create(&"exporter", &()),
            Err(ConstructionError::UnknownKey)
        );
    }

    #[test]
    fn selects_distinct_constructors_by_typed_key_and_passes_configuration() {
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        enum LabelKind {
            Plain,
            Prefixed,
        }

        let prefix = String::from("Draft");
        let mut registry = FactoryRegistry::<LabelKind, str, String, ()>::new();
        registry
            .register(LabelKind::Plain, |name| Ok(name.to_owned()))
            .expect("register plain label");
        registry
            .register(LabelKind::Prefixed, |name| Ok(format!("{prefix}: {name}")))
            .expect("register prefixed label");

        assert_eq!(
            registry.create(&LabelKind::Prefixed, "Report"),
            Ok(String::from("Draft: Report"))
        );
        assert_eq!(
            registry.create(&LabelKind::Plain, "Report"),
            Ok(String::from("Report"))
        );
        assert_eq!(
            registry.create(&LabelKind::Prefixed, "Invoice"),
            Ok(String::from("Draft: Invoice"))
        );
    }

    #[test]
    fn duplicate_returns_rejected_inputs_and_preserves_original_factory() {
        let key = String::from("report");
        let rejected_key_allocation = key.as_ptr();
        let backup = String::from("backup");
        let mut registry = FactoryRegistry::<String, str, String, ()>::new();
        registry
            .register(String::from("report"), |name| Ok(name.to_owned()))
            .expect("register primary factory");
        let rejected = registry
            .register(key, move |name| Ok(format!("{backup}: {name}")))
            .expect_err("duplicate key");
        assert_eq!(rejected.key, "report");
        assert_eq!(rejected.key.as_ptr(), rejected_key_allocation);
        assert_eq!(
            registry.create(&rejected.key, "daily"),
            Ok(String::from("daily"))
        );

        let replacement_key = String::from("backup");
        registry
            .register(replacement_key, rejected.factory)
            .expect("register recovered factory under a new key");
        assert_eq!(
            registry.create(&String::from("backup"), "daily"),
            Ok(String::from("backup: daily"))
        );
    }

    #[test]
    fn only_successful_lookups_invoke_the_registered_factory_once() {
        let calls = Cell::new(0);
        let mut registry = FactoryRegistry::<&str, (), (), ()>::new();
        registry
            .register("report", |()| {
                calls.set(calls.get() + 1);
                Ok(())
            })
            .expect("register report factory");

        assert!(registry.contains_key(&"report"));
        assert!(!registry.contains_key(&"missing"));
        assert_eq!(
            registry.create(&"missing", &()),
            Err(ConstructionError::UnknownKey)
        );
        assert_eq!(calls.get(), 0);
        assert_eq!(registry.create(&"report", &()), Ok(()));
        assert_eq!(calls.get(), 1);
    }

    #[test]
    fn preserves_constructor_error_and_allows_retry() {
        #[derive(Debug, PartialEq, Eq)]
        enum LabelError {
            EmptyName,
        }

        let mut registry = FactoryRegistry::<&str, str, String, LabelError>::new();
        registry
            .register("label", |name| {
                if name.is_empty() {
                    Err(LabelError::EmptyName)
                } else {
                    Ok(name.to_owned())
                }
            })
            .expect("register label factory");

        assert_eq!(
            registry.create(&"label", ""),
            Err(ConstructionError::Failed(LabelError::EmptyName))
        );
        assert_eq!(
            registry.create(&"label", "Daily"),
            Ok(String::from("Daily"))
        );
    }
}
