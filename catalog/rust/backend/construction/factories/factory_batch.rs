//! Preflight a batch of construction requests before selecting and invoking factories.

use crate::factory_registry::{ConstructionError, FactoryRegistry};

/// The first failure in the preflight or construction stage.
#[derive(Debug, PartialEq, Eq)]
pub struct BatchConstructionError<E> {
    /// Zero-based position of the failing request in the original batch.
    pub index: usize,
    /// Missing factory or factory-supplied error.
    pub cause: ConstructionError<E>,
}

/// Constructs products in input order, including repeated requests, only after
/// every requested key has a registered factory.
///
/// Empty requests produce an empty vector. Key ordering must stay stable for both
/// passes. Constructors run synchronously and may have side effects.
///
/// # Errors
/// Returns the first unknown key's index before any construction. If all keys
/// exist, returns the first construction failure and its index, dropping
/// already constructed products and skipping later requests. Side effects from
/// constructors that ran may persist after a failure.
///
/// # Panics
/// Panics from caller-defined key comparison, constructors or product destructors
/// propagate.
pub fn factory_batch<K: Ord, C, P, E>(
    registry: &FactoryRegistry<'_, K, C, P, E>,
    requests: &[(K, C)],
) -> Result<Vec<P>, BatchConstructionError<E>> {
    if let Some(index) = requests
        .iter()
        .position(|(key, _)| !registry.contains_key(key))
    {
        return Err(BatchConstructionError {
            index,
            cause: ConstructionError::UnknownKey,
        });
    }

    requests
        .iter()
        .enumerate()
        .map(|(index, (key, config))| {
            registry
                .create(key, config)
                .map_err(|cause| BatchConstructionError { index, cause })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn empty_batch_constructs_no_products() {
        let registry = FactoryRegistry::<&str, (), (), ()>::new();
        assert_eq!(factory_batch(&registry, &[]), Ok(Vec::new()));
    }

    #[test]
    fn preflight_reports_first_unknown_key_before_any_factory_runs() {
        let invoked = Cell::new(false);
        let mut registry = FactoryRegistry::<&str, (), (), &str>::new();
        registry
            .register("invalid_config", |()| {
                invoked.set(true);
                Err("invalid configuration")
            })
            .expect("register failing factory");

        let requests = [("invalid_config", ()), ("missing", ()), ("absent", ())];
        assert_eq!(
            factory_batch(&registry, &requests),
            Err(BatchConstructionError {
                index: 1,
                cause: ConstructionError::UnknownKey,
            })
        );
        assert!(!invoked.get());
    }

    #[test]
    fn constructs_in_request_order_including_duplicate_requests() {
        let calls = RefCell::new(Vec::new());
        let mut registry = FactoryRegistry::<&str, &str, String, ()>::new();
        registry
            .register("plain", |name| {
                calls.borrow_mut().push(("plain", *name));
                Ok((*name).to_owned())
            })
            .expect("register plain factory");
        registry
            .register("draft", |name| {
                calls.borrow_mut().push(("draft", *name));
                Ok(format!("Draft: {name}"))
            })
            .expect("register draft factory");

        let requests = [
            ("draft", "Report"),
            ("plain", "Invoice"),
            ("draft", "Report"),
        ];
        assert_eq!(
            factory_batch(&registry, &requests),
            Ok(vec![
                String::from("Draft: Report"),
                String::from("Invoice"),
                String::from("Draft: Report"),
            ])
        );
        assert_eq!(calls.borrow().as_slice(), &requests);
    }

    #[test]
    fn construction_failure_returns_index_and_cause_and_drops_prior_products() {
        struct Product<'a>(&'a Cell<bool>);
        impl Drop for Product<'_> {
            fn drop(&mut self) {
                self.0.set(true);
            }
        }

        let calls = RefCell::new(Vec::new());
        let dropped = Cell::new(false);
        let mut registry = FactoryRegistry::new();
        registry
            .register("report", |name: &&str| {
                calls.borrow_mut().push(*name);
                if *name == "invalid" {
                    Err("invalid report")
                } else {
                    Ok(Product(&dropped))
                }
            })
            .expect("register report factory");

        let requests = [
            ("report", "daily"),
            ("report", "invalid"),
            ("report", "weekly"),
        ];
        assert!(matches!(
            factory_batch(&registry, &requests),
            Err(BatchConstructionError {
                index: 1,
                cause: ConstructionError::Failed("invalid report"),
            })
        ));
        assert_eq!(calls.borrow().as_slice(), ["daily", "invalid"]);
        assert!(dropped.get());
    }
}
