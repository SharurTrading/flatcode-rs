//! Collect a fallible source iterator into bounded owned batches while preserving partial data on failure.

use std::num::NonZeroUsize;

/// Why collecting the next batch stopped.
#[derive(Debug, PartialEq, Eq)]
pub enum BatchFailure<T, E> {
    /// Source returned an error after yielding these successful items.
    Source {
        /// Successful items already received for this batch.
        partial: Vec<T>,
        /// Original source error.
        error: E,
    },
    /// Batch allocation failed before consuming another source item.
    Capacity(Vec<T>),
}

/// Bounded fallible batching iterator.
pub struct FallibleBatches<I> {
    source: I,
    limit: NonZeroUsize,
    done: bool,
}

impl<I> FallibleBatches<I> {
    /// Create a lazy adapter that consumes input only as batches are requested.
    #[must_use]
    pub const fn new(source: I, limit: NonZeroUsize) -> Self {
        Self {
            source,
            limit,
            done: false,
        }
    }

    /// Recover the source at its current position.
    #[must_use]
    pub fn into_inner(self) -> I {
        self.source
    }
}

impl<I, T, E> Iterator for FallibleBatches<I>
where
    I: Iterator<Item = Result<T, E>>,
{
    type Item = Result<Vec<T>, BatchFailure<T, E>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let mut batch = Vec::new();
        while batch.len() < self.limit.get() {
            if batch.try_reserve(1).is_err() {
                self.done = true;
                return Some(Err(BatchFailure::Capacity(batch)));
            }
            match self.source.next() {
                Some(Ok(item)) => batch.push(item),
                Some(Err(error)) => {
                    self.done = true;
                    return Some(Err(BatchFailure::Source {
                        partial: batch,
                        error,
                    }));
                }
                None => {
                    self.done = true;
                    break;
                }
            }
        }
        (!batch.is_empty()).then_some(Ok(batch))
    }
}

impl<I, T, E> std::iter::FusedIterator for FallibleBatches<I> where I: Iterator<Item = Result<T, E>> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_nonempty_batches_and_short_final_batch() {
        let source = [Ok::<_, ()>(1), Ok(2), Ok(3)].into_iter();
        let mut batches = FallibleBatches::new(source, NonZeroUsize::new(2).expect("positive"));
        assert_eq!(batches.next(), Some(Ok(vec![1, 2])));
        assert_eq!(batches.next(), Some(Ok(vec![3])));
        assert_eq!(batches.next(), None);
    }

    #[test]
    fn preserves_partial_successes_and_source_error() {
        let source = [Ok(String::from("a")), Err("invalid"), Ok(String::from("b"))].into_iter();
        let mut batches = FallibleBatches::new(source, NonZeroUsize::new(3).expect("positive"));
        assert_eq!(
            batches.next(),
            Some(Err(BatchFailure::Source {
                partial: vec![String::from("a")],
                error: "invalid"
            }))
        );
        assert_eq!(batches.next(), None);
        assert_eq!(batches.into_inner().next(), Some(Ok(String::from("b"))));
    }

    #[test]
    fn does_not_preallocate_declared_large_limit() {
        let source = [Ok::<_, ()>(1)].into_iter();
        let mut batches = FallibleBatches::new(source, NonZeroUsize::MAX);
        assert_eq!(batches.next(), Some(Ok(vec![1])));
        assert_eq!(batches.next(), None);
    }
}
