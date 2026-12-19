//! In-process typed request dispatch to independently registered handlers.

use std::{
    any::{Any, TypeId},
    collections::{HashMap, hash_map::Entry},
    fmt,
};

/// A caller-defined request and its associated response and error types.
pub trait Request: 'static {
    /// Handler's successful response.
    type Response: 'static;
    /// Handler's application-defined error.
    type Error: 'static;
}

type Handler<Q> = Box<dyn FnMut(&Q) -> Result<<Q as Request>::Response, <Q as Request>::Error>>;

/// Rejected registration that returns the original callback.
pub struct DuplicateHandler<F> {
    /// Rejected callback.
    pub handler: F,
}

impl<F> fmt::Debug for DuplicateHandler<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DuplicateHandler")
            .finish_non_exhaustive()
    }
}

impl<F> fmt::Display for DuplicateHandler<F> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("handler already registered for request type")
    }
}

impl<F> std::error::Error for DuplicateHandler<F> {}

/// Failure to dispatch a typed request.
#[derive(Debug, PartialEq, Eq)]
pub enum DispatchError<E> {
    /// The request type has no registered handler.
    Unregistered,
    /// The selected handler returned an error.
    Failed(E),
}

/// Type-keyed registry of synchronous request/reply handlers.
///
/// Every request type has at most one handler, even when request types share
/// response or error types. Handlers must own their captured state or borrow
/// static state. Callbacks must not recursively borrow this mediator.
#[derive(Default)]
pub struct RequestMediator {
    handlers: HashMap<TypeId, Box<dyn Any>>,
}

impl RequestMediator {
    /// Creates a mediator with no handlers.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers one callback for the specified request type.
    ///
    /// # Errors
    /// Returns the rejected handler if the request type already has one,
    /// leaving that registration intact.
    pub fn register<Q, F>(&mut self, handler: F) -> Result<(), DuplicateHandler<F>>
    where
        Q: Request,
        F: FnMut(&Q) -> Result<Q::Response, Q::Error> + 'static,
    {
        match self.handlers.entry(TypeId::of::<Q>()) {
            Entry::Vacant(entry) => {
                let callback: Handler<Q> = Box::new(handler);
                entry.insert(Box::new(callback));
                Ok(())
            }
            Entry::Occupied(_) => Err(DuplicateHandler { handler }),
        }
    }

    /// Removes the handler for the request type, returning whether it existed.
    ///
    /// # Panics
    /// Propagates a panic if dropping a caller-provided handler panics.
    pub fn unregister<Q: Request>(&mut self) -> bool {
        self.handlers.remove(&TypeId::of::<Q>()).is_some()
    }

    /// Invokes the registered handler for this request's concrete type once.
    ///
    /// # Errors
    /// Returns `Unregistered` when no handler exists, or `Failed` carrying
    /// the error returned from the callback. The caller retains the request.
    ///
    /// # Panics
    /// Propagates panics from the caller-provided handler.
    pub fn dispatch<Q: Request>(
        &mut self,
        request: &Q,
    ) -> Result<Q::Response, DispatchError<Q::Error>> {
        let handler = self
            .handlers
            .get_mut(&TypeId::of::<Q>())
            .and_then(|handler| handler.downcast_mut::<Handler<Q>>())
            .ok_or(DispatchError::Unregistered)?;
        handler(request).map_err(DispatchError::Failed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Report(String);
    struct Export(String);

    impl Request for Report {
        type Response = String;
        type Error = &'static str;
    }

    impl Request for Export {
        type Response = String;
        type Error = &'static str;
    }

    struct Lookup;
    impl Request for Lookup {
        type Response = usize;
        type Error = ();
    }

    #[test]
    fn dispatches_by_request_type_even_with_identical_response_types() {
        let mut mediator = RequestMediator::new();
        mediator
            .register(|report: &Report| Ok(format!("print {}", report.0)))
            .expect("register report");
        mediator
            .register(|export: &Export| Ok(format!("export {}", export.0)))
            .expect("register export");
        mediator
            .register(|_: &Lookup| Ok(42))
            .expect("register lookup");

        assert_eq!(
            mediator.dispatch(&Report(String::from("daily"))),
            Ok(String::from("print daily"))
        );
        assert_eq!(
            mediator.dispatch(&Export(String::from("daily"))),
            Ok(String::from("export daily"))
        );
        assert_eq!(mediator.dispatch(&Lookup), Ok(42));
    }

    #[test]
    fn duplicate_registration_keeps_original_and_returns_rejected_handler() {
        let mut mediator = RequestMediator::new();
        mediator
            .register(|_: &Lookup| Ok(42))
            .expect("register primary");
        let rejected = mediator
            .register(|_: &Lookup| Ok(100))
            .expect_err("duplicate registration");

        assert_eq!(mediator.dispatch(&Lookup), Ok(42));
        assert!(mediator.unregister::<Lookup>());

        mediator
            .register(rejected.handler)
            .expect("register recovered callback");
        assert_eq!(mediator.dispatch(&Lookup), Ok(100));
    }

    #[test]
    fn request_type_that_is_missing_or_removed_is_reported() {
        let mut mediator = RequestMediator::new();
        assert_eq!(mediator.dispatch(&Lookup), Err(DispatchError::Unregistered));
        assert!(!mediator.unregister::<Lookup>());

        mediator
            .register(|_: &Lookup| Ok(42))
            .expect("register lookup");
        assert!(mediator.unregister::<Lookup>());
        assert_eq!(mediator.dispatch(&Lookup), Err(DispatchError::Unregistered));
    }

    #[test]
    fn handler_error_remains_typed_and_request_is_available_for_retry() {
        let mut first = true;
        let mut mediator = RequestMediator::new();
        mediator
            .register(move |report: &Report| {
                if std::mem::take(&mut first) {
                    Err("offline")
                } else {
                    Ok(report.0.to_uppercase())
                }
            })
            .expect("register report");

        let request = Report(String::from("daily"));
        assert_eq!(
            mediator.dispatch(&request),
            Err(DispatchError::Failed("offline"))
        );
        assert_eq!(mediator.dispatch(&request), Ok(String::from("DAILY")));
    }
}
