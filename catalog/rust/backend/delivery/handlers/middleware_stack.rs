//! Synchronous around-handler middleware with an at-most-once continuation.

type Middleware<'a, Q, R, E> =
    Box<dyn for<'next> FnMut(Q, Next<'next, 'a, Q, R, E>) -> Result<R, E> + 'a>;

/// Remaining middleware and terminal handler for this invocation.
///
/// Consuming the continuation invokes the downstream portion at most once.
/// Middleware can instead return its own result without calling downstream.
pub struct Next<'next, 'a, Q, R, E> {
    layers: &'next mut [Middleware<'a, Q, R, E>],
    terminal: &'next mut dyn FnMut(Q) -> Result<R, E>,
}

impl<Q, R, E> Next<'_, '_, Q, R, E> {
    /// Runs the remainder of the stack with the supplied request.
    ///
    /// # Errors
    /// Propagates the downstream result's error.
    ///
    /// # Panics
    /// Propagates panics from caller-supplied middleware or the terminal.
    pub fn run(self, request: Q) -> Result<R, E> {
        if let Some((middleware, remaining)) = self.layers.split_first_mut() {
            let next = Next {
                layers: remaining,
                terminal: self.terminal,
            };
            middleware(request, next)
        } else {
            (self.terminal)(request)
        }
    }
}

/// Runtime-composed middleware for request processing.
///
/// Layers run outward to inward in append order. A layer may transform a
/// request before passing it onward, then transform or observe the result
/// before returning. Each layer owns its own error handling. The caller keeps
/// stack depth appropriate for synchronous nested function calls.
pub struct MiddlewareStack<'a, Q, R, E> {
    layers: Vec<Middleware<'a, Q, R, E>>,
}

impl<Q, R, E> Default for MiddlewareStack<'_, Q, R, E> {
    fn default() -> Self {
        Self { layers: Vec::new() }
    }
}

impl<'a, Q, R, E> MiddlewareStack<'a, Q, R, E> {
    /// Creates a stack containing no middleware.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends an inner layer, after the existing outer layers.
    pub fn push(
        &mut self,
        middleware: impl for<'next> FnMut(Q, Next<'next, 'a, Q, R, E>) -> Result<R, E> + 'a,
    ) {
        self.layers.push(Box::new(middleware));
    }

    /// Calls the outermost layer, which may continue through to the terminal.
    ///
    /// # Errors
    /// Returns the result of the outermost layer, or the terminal's result
    /// when the stack is empty.
    ///
    /// # Panics
    /// Propagates panics from caller-supplied middleware or the terminal.
    pub fn run(&mut self, request: Q, mut terminal: impl FnMut(Q) -> Result<R, E>) -> Result<R, E> {
        Next {
            layers: &mut self.layers,
            terminal: &mut terminal,
        }
        .run(request)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[test]
    fn appended_layers_wrap_the_terminal_in_nested_order() {
        let trace = RefCell::new(Vec::new());
        let mut stack = MiddlewareStack::<String, String, ()>::new();
        stack.push(|request, next| {
            trace.borrow_mut().push("outer before");
            let response = next.run(request);
            trace.borrow_mut().push("outer after");
            response.map(|name| format!("[{name}]"))
        });
        stack.push(|mut request, next| {
            trace.borrow_mut().push("inner before");
            request.push_str(" report");
            let response = next.run(request);
            trace.borrow_mut().push("inner after");
            response.map(|name| format!("({name})"))
        });

        assert_eq!(
            stack.run(String::from("daily"), |request| {
                trace.borrow_mut().push("terminal");
                Ok(request.to_uppercase())
            }),
            Ok(String::from("[(DAILY REPORT)]"))
        );
        assert_eq!(
            *trace.borrow(),
            [
                "outer before",
                "inner before",
                "terminal",
                "inner after",
                "outer after"
            ]
        );
    }

    #[test]
    fn rejecting_layer_skips_every_inner_layer_and_terminal() {
        let called = Cell::new(false);
        let mut stack = MiddlewareStack::<&str, (), &str>::new();
        stack.push(|_, _| Err("rejected"));
        stack.push(|request, next| {
            called.set(true);
            next.run(request)
        });

        assert_eq!(
            stack.run("restricted", |_| {
                called.set(true);
                Ok(())
            }),
            Err("rejected")
        );
        assert!(!called.get());
    }

    #[test]
    fn outer_layers_observe_downstream_errors_in_reverse_order() {
        let trace = RefCell::new(Vec::new());
        let mut stack = MiddlewareStack::<&str, (), &str>::new();
        stack.push(|request, next| {
            let result = next.run(request);
            trace.borrow_mut().push(("outer", result));
            result
        });
        stack.push(|request, next| {
            let result = next.run(request);
            trace.borrow_mut().push(("inner", result));
            result
        });

        assert_eq!(stack.run("save", |_| Err("offline")), Err("offline"));
        assert_eq!(
            *trace.borrow(),
            [("inner", Err("offline")), ("outer", Err("offline"))]
        );
    }

    #[test]
    fn empty_stack_invokes_terminal_exactly_once() {
        let mut stack = MiddlewareStack::<&str, usize, ()>::new();
        let mut received = Vec::new();
        assert_eq!(
            stack.run("daily", |name| {
                received.push(name);
                Ok(name.len())
            }),
            Ok(5)
        );
        assert_eq!(received, ["daily"]);
    }

    #[test]
    fn stack_can_process_successive_requests_with_stateful_layers() {
        let mut first = true;
        let mut stack = MiddlewareStack::<&str, &str, &str>::new();
        stack.push(move |request, next| {
            if std::mem::take(&mut first) {
                Err("first request rejected")
            } else {
                next.run(request)
            }
        });

        assert_eq!(stack.run("daily", Ok), Err("first request rejected"));
        assert_eq!(stack.run("daily", Ok), Ok("daily"));
    }
}
