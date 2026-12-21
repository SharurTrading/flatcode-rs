//! Read caller-injected ticks while rejecting time regression without advancing the last accepted observation.

/// Failure reading a monotonic tick source.
#[derive(Debug, PartialEq, Eq)]
pub enum TickError<E> {
    /// Injected source returned an error.
    Source(E),
    /// New observation precedes the prior accepted observation.
    Regressed {
        /// Last accepted tick.
        previous: u64,
        /// Regressing observation.
        observed: u64,
    },
}

/// Caller-provided time source with monotonic observation checking.
pub struct MonotonicTickSource<F> {
    source: F,
    last: Option<u64>,
}

impl<F, E> MonotonicTickSource<F>
where
    F: FnMut() -> Result<u64, E>,
{
    /// Construct a source adapter without reading time.
    #[must_use]
    pub const fn new(source: F) -> Self {
        Self { source, last: None }
    }

    /// Read and accept one observation if it preserves monotonic order.
    ///
    /// # Errors
    /// Reports caller source errors and observed regression without modifying the last accepted tick.
    pub fn read(&mut self) -> Result<u64, TickError<E>> {
        let observed = (self.source)().map_err(TickError::Source)?;
        if let Some(previous) = self.last
            && observed < previous
        {
            return Err(TickError::Regressed { previous, observed });
        }
        self.last = Some(observed);
        Ok(observed)
    }

    /// Return the last accepted observation.
    #[must_use]
    pub const fn last(&self) -> Option<u64> {
        self.last
    }

    /// Recover the owned injected source.
    #[must_use]
    pub fn into_source(self) -> F {
        self.source
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_regression_and_preserves_last_accepted_tick() {
        let mut observations = [Ok::<_, ()>(10), Ok(10), Ok(8), Ok(12)].into_iter();
        let mut source = MonotonicTickSource::new(|| observations.next().expect("fixture"));
        assert_eq!(source.last(), None);
        assert_eq!(source.read(), Ok(10));
        assert_eq!(source.read(), Ok(10));
        assert_eq!(
            source.read(),
            Err(TickError::Regressed {
                previous: 10,
                observed: 8
            })
        );
        assert_eq!(source.last(), Some(10));
        assert_eq!(source.read(), Ok(12));
    }

    #[test]
    fn source_error_does_not_fabricate_time() {
        let mut observations = [Ok(5), Err("unavailable")].into_iter();
        let mut source = MonotonicTickSource::new(|| observations.next().expect("fixture"));
        assert_eq!(source.read(), Ok(5));
        assert_eq!(source.read(), Err(TickError::Source("unavailable")));
        assert_eq!(source.last(), Some(5));
    }
}
