//! Match asynchronous results to bounded unique request contexts.

use std::{collections::BTreeMap, num::NonZeroUsize};

use crate::fence_counter::{Fence, FenceCounter};

/// Rejected request registration retains the context.
#[derive(Debug, PartialEq, Eq)]
pub enum CorrelationError<T> {
    /// Pending context capacity is exhausted.
    Full(T),
    /// Correlation IDs are exhausted.
    Exhausted(T),
}

/// A bounded pending-request table with one-time result correlation.
///
/// IDs are never reused by the table, even after cancellation.
#[derive(Debug)]
pub struct CorrelationTable<T> {
    pending: BTreeMap<Fence, T>,
    capacity: NonZeroUsize,
    counter: FenceCounter,
}

impl<T> CorrelationTable<T> {
    /// Creates an empty correlation table.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            pending: BTreeMap::new(),
            capacity,
            counter: FenceCounter::default(),
        }
    }

    /// Registers context for a new correlated request.
    ///
    /// # Errors
    /// Returns the original context when full or out of IDs.
    pub fn register(&mut self, context: T) -> Result<Fence, CorrelationError<T>> {
        if self.pending.len() == self.capacity.get() {
            return Err(CorrelationError::Full(context));
        }
        let Some(id) = self.counter.issue() else {
            return Err(CorrelationError::Exhausted(context));
        };
        self.pending.insert(id, context);
        Ok(id)
    }

    /// Removes the pending request context and pairs it with a result.
    ///
    /// # Errors
    /// Returns the original result if no matching request context remains.
    pub fn resolve<R>(&mut self, id: Fence, result: R) -> Result<(T, R), R> {
        match self.pending.remove(&id) {
            Some(context) => Ok((context, result)),
            None => Err(result),
        }
    }

    /// Cancels a pending request and recovers its context.
    pub fn cancel(&mut self, id: Fence) -> Option<T> {
        self.pending.remove(&id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let mut requests = CorrelationTable::new(NonZeroUsize::new(2).unwrap());
        let a = requests.register("first").unwrap();
        let b = requests.register("second").unwrap();
        assert_eq!(
            requests.register("extra"),
            Err(CorrelationError::Full("extra"))
        );
        assert_eq!(requests.resolve(b, 2), Ok(("second", 2)));
        assert_eq!(requests.resolve(b, 3), Err(3));
        assert_eq!(requests.cancel(a), Some("first"));
        let c = requests.register("third").unwrap();
        assert!(c > b);
        assert_eq!(requests.resolve(a, 1), Err(1));
        assert_eq!(requests.resolve(c, 4), Ok(("third", 4)));
    }
}
