//! Defer resource acquisition, retry failures and explicitly release successful resources.

/// Failure to initialize a resource or perform an operation on it.
#[derive(Debug, PartialEq, Eq)]
pub enum DeferredError<I, O> {
    /// Initialization failed; the requested operation did not run.
    Initialize(I),
    /// The operation failed after successful initialization.
    Operation(O),
}

/// A resource whose caller-supplied initializer is retained across attempts.
///
/// An initialization error leaves the resource absent. Success is reused until
/// the resource is explicitly taken. Calls require exclusive access and run
/// synchronously. The caller owns cleanup and retry policy.
pub struct DeferredResource<T, F> {
    initialize: F,
    resource: Option<T>,
}

impl<T, F> DeferredResource<T, F> {
    /// Stores the initializer without invoking it.
    pub fn new<E>(initialize: F) -> Self
    where
        F: FnMut() -> Result<T, E>,
    {
        Self {
            initialize,
            resource: None,
        }
    }

    /// Borrows an already initialized resource, without initializing it.
    #[must_use]
    pub fn ready(&self) -> Option<&T> {
        self.resource.as_ref()
    }

    /// Borrows the existing resource or attempts to initialize it once.
    ///
    /// # Errors
    /// Returns the initializer's error and stays uninitialized on failure.
    ///
    /// # Panics
    /// Panics from the initializer propagate.
    pub fn get<E>(&mut self) -> Result<&mut T, E>
    where
        F: FnMut() -> Result<T, E>,
    {
        match self.resource {
            Some(ref mut resource) => Ok(resource),
            None => Ok(self.resource.insert((self.initialize)()?)),
        }
    }

    /// Initializes on demand before invoking an operation with a borrowed request.
    ///
    /// # Errors
    /// Initialization failure skips the operation. An operation failure leaves
    /// the initialized resource in place, including any mutations it made.
    ///
    /// # Panics
    /// Panics from the initializer or operation propagate.
    pub fn invoke<Q: ?Sized, R, I, O>(
        &mut self,
        request: &Q,
        operation: impl FnOnce(&mut T, &Q) -> Result<R, O>,
    ) -> Result<R, DeferredError<I, O>>
    where
        F: FnMut() -> Result<T, I>,
    {
        let resource = self.get().map_err(DeferredError::Initialize)?;
        operation(resource, request).map_err(DeferredError::Operation)
    }

    /// Returns the current resource by ownership and makes the next use
    /// initialize again. Does nothing if initialization has yet to succeed.
    pub fn take(&mut self) -> Option<T> {
        self.resource.take()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn creation_and_inspection_do_not_initialize() {
        let attempts = Cell::new(0);
        let mut resource = DeferredResource::new(|| {
            attempts.set(attempts.get() + 1);
            Ok::<_, ()>(String::from("connection"))
        });

        assert!(resource.ready().is_none());
        assert_eq!(resource.take(), None);
        assert_eq!(attempts.get(), 0);
    }

    #[test]
    fn first_failure_is_retried_and_success_is_reused_until_taken() {
        let attempts = Cell::new(0);
        let mut resource = DeferredResource::new(|| {
            attempts.set(attempts.get() + 1);
            if attempts.get() == 1 {
                Err("connection refused")
            } else {
                Ok(format!("connection {}", attempts.get()))
            }
        });

        assert_eq!(resource.get(), Err("connection refused"));
        assert!(resource.ready().is_none());
        resource.get().expect("second attempt connects").push('!');
        assert_eq!(
            resource.get().map(|value| value.as_str()),
            Ok("connection 2!")
        );
        assert_eq!(attempts.get(), 2);
        assert_eq!(resource.take(), Some(String::from("connection 2!")));
        assert!(resource.ready().is_none());
        assert_eq!(
            resource.get().map(|value| value.as_str()),
            Ok("connection 3")
        );
    }

    #[test]
    fn failed_initialization_skips_operation_and_preserves_borrowed_input() {
        let operations = Cell::new(0);
        let mut resource = DeferredResource::<String, _>::new(|| Err("offline"));
        let request = String::from("invoice");

        assert_eq!(
            resource.invoke(&request, |_, _| {
                operations.set(operations.get() + 1);
                Ok::<_, ()>(())
            }),
            Err(DeferredError::Initialize("offline"))
        );
        assert_eq!(operations.get(), 0);
        assert_eq!(request, "invoice");
    }

    #[test]
    fn failed_operation_is_not_retried_or_used_to_reset_resource() {
        let attempts = Cell::new(0);
        let operations = Cell::new(0);
        let mut resource = DeferredResource::new(|| {
            attempts.set(attempts.get() + 1);
            Ok::<_, ()>(Vec::<String>::new())
        });

        assert_eq!(
            resource.invoke("invoice", |records, request: &str| {
                operations.set(operations.get() + 1);
                records.push(request.to_owned());
                Err::<(), _>("response lost")
            }),
            Err(DeferredError::Operation("response lost"))
        );
        assert_eq!(operations.get(), 1);
        assert_eq!(
            resource.invoke("report", |records, request: &str| {
                records.push(request.to_owned());
                Ok::<_, ()>(records.len())
            }),
            Ok(2)
        );
        assert_eq!(attempts.get(), 1);
    }
}
