//! Construct a replacement resource before committing its configuration.

/// A failed resource construction with its unused configuration for recovery.
#[derive(Debug, PartialEq, Eq)]
pub struct ActivationError<C, E> {
    /// Configuration supplied for the failed attempt.
    pub config: C,
    /// Error reported by the constructor.
    pub cause: E,
}

/// Pairs an active resource with the configuration from which it was built.
///
/// The caller supplies synchronous constructors, which must implement the
/// configuration's meaning. The caller owns external effects, cleanup and
/// coordination with users of the resource.
pub struct ActiveResource<C, R> {
    config: C,
    resource: R,
}

impl<C, R> ActiveResource<C, R> {
    /// Constructs the initial resource from its owned configuration.
    ///
    /// # Errors
    /// Returns the configuration and constructor error on failure.
    ///
    /// # Panics
    /// Panics from the constructor propagate.
    pub fn try_new<E>(
        config: C,
        activate: impl FnOnce(&C) -> Result<R, E>,
    ) -> Result<Self, ActivationError<C, E>> {
        match activate(&config) {
            Ok(resource) => Ok(Self { config, resource }),
            Err(cause) => Err(ActivationError { config, cause }),
        }
    }

    /// Borrows the currently active configuration and resource together.
    #[must_use]
    pub fn current(&self) -> (&C, &R) {
        (&self.config, &self.resource)
    }

    /// Constructs a replacement, then switches both configuration and resource
    /// together. Returns the previous pair for explicit cleanup.
    ///
    /// # Errors
    /// Returns the attempted configuration and constructor error on failure,
    /// leaving the old pair active. Constructor effects may persist.
    ///
    /// # Panics
    /// Panics from the constructor propagate.
    pub fn reconfigure<E>(
        &mut self,
        config: C,
        activate: impl FnOnce(&C) -> Result<R, E>,
    ) -> Result<Self, ActivationError<C, E>> {
        let replacement = Self::try_new(config, activate)?;
        Ok(std::mem::replace(self, replacement))
    }

    /// Consumes the active pair, yielding its configuration and resource.
    #[must_use]
    pub fn into_parts(self) -> (C, R) {
        (self.config, self.resource)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::Cell, rc::Rc};

    #[test]
    fn initial_failure_returns_original_configuration() {
        let config = String::from("offline");
        let allocation = config.as_ptr();
        let failure = ActiveResource::<String, ()>::try_new(config, |_| Err("refused"));
        let failure = failure.err().expect("activation must fail");

        assert_eq!(failure.config, "offline");
        assert_eq!(failure.config.as_ptr(), allocation);
        assert_eq!(failure.cause, "refused");
    }

    #[test]
    fn failed_reconfiguration_preserves_active_pair_and_allows_retry() {
        let connect = |location: &String| Ok::<_, &str>(format!("connection:{location}"));
        let mut active =
            ActiveResource::try_new(String::from("primary"), connect).expect("activate primary");

        let rejected = active
            .reconfigure(String::from("secondary"), |_| Err("offline"))
            .err()
            .expect("reject offline connection");
        assert_eq!(rejected.cause, "offline");
        assert_eq!(active.current().0, "primary");
        assert_eq!(active.current().1, "connection:primary");

        let previous = active.reconfigure(rejected.config, connect).expect("retry");
        assert_eq!(
            active.into_parts(),
            (
                String::from("secondary"),
                String::from("connection:secondary")
            )
        );
        assert_eq!(
            previous.into_parts(),
            (String::from("primary"), String::from("connection:primary"))
        );
    }

    #[test]
    fn previous_resource_stays_owned_until_caller_releases_it() {
        struct Connection(Rc<Cell<usize>>);

        impl Drop for Connection {
            fn drop(&mut self) {
                self.0.set(self.0.get() + 1);
            }
        }

        let closes = Rc::new(Cell::new(0));
        let connect = |_: &&str| Ok::<_, ()>(Connection(Rc::clone(&closes)));
        let mut active = ActiveResource::try_new("primary", connect).expect("connect primary");
        let previous = active
            .reconfigure("secondary", connect)
            .expect("connect replacement");

        assert_eq!(active.current().0, &"secondary");
        assert_eq!(previous.current().0, &"primary");
        assert_eq!(closes.get(), 0);
        drop(previous);
        assert_eq!(closes.get(), 1);
        drop(active);
        assert_eq!(closes.get(), 2);
    }
}
