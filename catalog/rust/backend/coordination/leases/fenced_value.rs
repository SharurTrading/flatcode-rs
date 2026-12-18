//! Guard writes against stale ownership generations and out-of-order revisions.

use crate::fence_counter::Fence;

/// A write stamp ordered first by lease generation, then by a within-generation revision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct FencedStamp {
    /// Ownership fence issued by the authoritative counter.
    pub fence: Fence,
    /// Monotonic update number within the ownership generation.
    pub revision: u64,
}

/// A value accepting only strictly newer fenced writes.
#[derive(Debug)]
pub struct FencedValue<T> {
    stamp: FencedStamp,
    value: T,
}

impl<T> FencedValue<T> {
    /// Creates a stored value with its last accepted stamp.
    #[must_use]
    pub fn new(stamp: FencedStamp, value: T) -> Self {
        Self { stamp, value }
    }

    /// Replaces the value only when the stamp strictly advances.
    ///
    /// # Errors
    /// Returns the rejected stamp and value unchanged for a stale or duplicate write.
    pub fn write(&mut self, stamp: FencedStamp, value: T) -> Result<T, (FencedStamp, T)> {
        if stamp <= self.stamp {
            return Err((stamp, value));
        }
        self.stamp = stamp;
        Ok(std::mem::replace(&mut self.value, value))
    }

    /// Returns the current stamp and value.
    #[must_use]
    pub fn current(&self) -> (FencedStamp, &T) {
        (self.stamp, &self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fence_counter::FenceCounter;

    #[test]
    fn accepts_newer_revisions_and_fences_and_returns_stale_writes() {
        let mut source = FenceCounter::default();
        let first = source.issue().expect("fence counter has room");
        let second = source.issue().expect("fence counter has room");
        let stamp = |fence, revision| FencedStamp { fence, revision };
        let mut value = FencedValue::new(stamp(first, 10), "old");
        assert_eq!(
            value.write(stamp(first, 9), "late"),
            Err((stamp(first, 9), "late"))
        );
        assert_eq!(value.write(stamp(first, 11), "updated"), Ok("old"));
        assert_eq!(value.write(stamp(second, 0), "new owner"), Ok("updated"));
        assert_eq!(
            value.write(stamp(first, u64::MAX), "stale owner"),
            Err((stamp(first, u64::MAX), "stale owner"))
        );
        assert_eq!(value.current(), (stamp(second, 0), &"new owner"));
    }
}
