//! Ordered ownership-preserving request handling.

type Handler<'a, Q, R, E> = Box<dyn FnMut(Q) -> Handling<Q, R, E> + 'a>;

/// Outcome of one handler, or of dispatch through an entire chain.
#[derive(Debug, PartialEq, Eq)]
pub enum Handling<Q, R, E> {
    /// The request was accepted and completed.
    Handled(R),
    /// The request is still available for another handler.
    Declined(Q),
    /// The accepting handler failed, returning the request for recovery.
    Failed {
        /// Recovered request.
        request: Q,
        /// Handler's error.
        error: E,
    },
}

/// Synchronous request handlers registered in precedence order.
///
/// Each declining handler must return the request intact and leave it safe
/// for another handler to try. The chain does not undo handler side effects.
/// Handlers may borrow state that outlives the chain.
pub struct HandlerChain<'a, Q, R, E> {
    handlers: Vec<Handler<'a, Q, R, E>>,
}

impl<Q, R, E> Default for HandlerChain<'_, Q, R, E> {
    fn default() -> Self {
        Self {
            handlers: Vec::new(),
        }
    }
}

impl<'a, Q, R, E> HandlerChain<'a, Q, R, E> {
    /// Creates an empty chain.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a handler after all existing handlers.
    pub fn push(&mut self, handler: impl FnMut(Q) -> Handling<Q, R, E> + 'a) {
        self.handlers.push(Box::new(handler));
    }

    /// Passes ownership to each handler until one accepts or fails.
    ///
    /// Returns the request if all handlers decline, including an empty chain.
    ///
    /// # Panics
    /// Propagates panics from caller-provided handlers.
    pub fn dispatch(&mut self, mut request: Q) -> Handling<Q, R, E> {
        for handler in &mut self.handlers {
            match handler(request) {
                Handling::Declined(unhandled) => request = unhandled,
                terminal @ (Handling::Handled(_) | Handling::Failed { .. }) => return terminal,
            }
        }
        Handling::Declined(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn first_accepting_handler_stops_the_chain() {
        let later_calls = Cell::new(false);
        let mut chain = HandlerChain::<String, String, ()>::new();
        chain.push(Handling::Declined);
        chain.push(|request| Handling::Handled(request.to_uppercase()));
        chain.push(|request| {
            later_calls.set(true);
            Handling::Handled(request)
        });

        assert_eq!(
            chain.dispatch(String::from("report")),
            Handling::Handled(String::from("REPORT"))
        );
        assert!(!later_calls.get());
    }

    #[test]
    fn all_declining_handlers_return_the_owned_request() {
        let request = String::from("unsupported request");
        let original_allocation = request.as_ptr();
        let mut chain = HandlerChain::<String, (), ()>::new();
        chain.push(Handling::Declined);
        chain.push(Handling::Declined);
        let outcome = chain.dispatch(request);

        assert!(matches!(outcome, Handling::Declined(ref request)
            if request == "unsupported request" && request.as_ptr() == original_allocation));
    }

    #[test]
    fn empty_chain_declines_the_request() {
        let mut chain = HandlerChain::<String, (), ()>::new();
        assert_eq!(
            chain.dispatch(String::from("unrouted")),
            Handling::Declined(String::from("unrouted"))
        );
    }

    #[test]
    fn accepting_failure_returns_request_and_skips_fallback() {
        let calls = Cell::new(false);
        let mut chain = HandlerChain::<String, (), &str>::new();
        chain.push(|request| Handling::Failed {
            request,
            error: "unavailable",
        });
        chain.push(|_| {
            calls.set(true);
            Handling::Handled(())
        });

        assert_eq!(
            chain.dispatch(String::from("save")),
            Handling::Failed {
                request: String::from("save"),
                error: "unavailable",
            }
        );
        assert!(!calls.get());
    }

    #[test]
    fn reused_chain_preserves_stateful_handlers() {
        let mut available = true;
        let mut chain = HandlerChain::<&str, &str, ()>::new();
        chain.push(move |request| {
            if std::mem::take(&mut available) {
                Handling::Handled(request)
            } else {
                Handling::Declined(request)
            }
        });
        assert_eq!(chain.dispatch("first"), Handling::Handled("first"));
        assert_eq!(chain.dispatch("second"), Handling::Declined("second"));
    }
}
