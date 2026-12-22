//! A pollable latest value whose version every replacement advances.

/// A value subscribers poll by version until they catch up.
///
/// Unlike an optimistic versioned value, writers here replace
/// unconditionally: propagation is eventual, so the newest value wins and
/// intermediate values may never be observed. Every `set` bumps the
/// version, even when the new value equals the old one, because this type
/// imposes no equality bound and treats each write as a publication.
/// Readers keep the last version they saw and ask for a clone only when
/// the value moved past it.
#[derive(Debug, Clone)]
pub struct EventualValue<T> {
    value: T,
    version: u64,
}

impl<T: Clone> EventualValue<T> {
    /// Wraps the initial value at version 0.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self { value, version: 0 }
    }

    /// Replaces the value and returns the new version.
    ///
    /// The version always advances, saturating at `u64::MAX`, even if
    /// the stored value happens to be unchanged.
    pub fn set(&mut self, value: T) -> u64 {
        self.value = value;
        self.version = self.version.saturating_add(1);
        self.version
    }

    /// Borrows the current value together with its version.
    #[must_use]
    pub const fn get(&self) -> (&T, u64) {
        (&self.value, self.version)
    }

    /// Clones the value when its version is past `seen_version`.
    #[must_use]
    pub fn get_if_newer(&self, seen_version: u64) -> Option<(T, u64)> {
        if self.version > seen_version {
            Some((self.value.clone(), self.version))
        } else {
            None
        }
    }

    /// Returns the current version, where a new subscriber starts.
    ///
    /// Starting at this cursor means the current value is not delivered
    /// as new; only later replacements are.
    #[must_use]
    pub const fn cursor(&self) -> u64 {
        self.version
    }

    /// Replaces the value only when `expected_version` is current.
    ///
    /// # Errors
    /// Returns the supplied value unchanged, storing nothing, when the
    /// current version differs from `expected_version`.
    pub fn replace_if(&mut self, expected_version: u64, value: T) -> Result<u64, T> {
        if self.version != expected_version {
            return Err(value);
        }
        Ok(self.set(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_value_starts_at_version_zero() {
        let eventual = EventualValue::new("initial");
        assert_eq!(eventual.get(), (&"initial", 0));
        assert_eq!(eventual.cursor(), 0);
        assert_eq!(eventual.get_if_newer(0), None);
    }

    #[test]
    fn set_advances_the_version_on_every_write() {
        let mut eventual = EventualValue::new(1_u32);
        assert_eq!(eventual.set(2), 1);
        // Writing an equal value is still a publication.
        assert_eq!(eventual.set(2), 2);
        assert_eq!(eventual.set(3), 3);
        assert_eq!(eventual.get(), (&3, 3));
    }

    #[test]
    fn get_if_newer_delivers_only_past_the_seen_version() {
        let mut eventual = EventualValue::new("a");
        let seen = eventual.set("b");
        assert_eq!(eventual.get_if_newer(seen), None);
        assert_eq!(eventual.get_if_newer(0), Some(("b", 1)));
        assert_eq!(eventual.set("c"), 2);
        assert_eq!(eventual.get_if_newer(seen), Some(("c", 2)));
    }

    #[test]
    fn cursor_starts_a_subscriber_at_the_latest_value() {
        let mut eventual = EventualValue::new("a");
        eventual.set("b");
        let subscriber_cursor = eventual.cursor();
        assert_eq!(eventual.get_if_newer(subscriber_cursor), None);
        eventual.set("c");
        assert_eq!(eventual.get_if_newer(subscriber_cursor), Some(("c", 2)));
    }

    #[test]
    fn replace_if_applies_only_from_the_current_version() {
        let mut eventual = EventualValue::new("a");
        assert_eq!(eventual.replace_if(0, "b"), Ok(1));
        assert_eq!(eventual.get(), (&"b", 1));
        assert_eq!(eventual.replace_if(1, "c"), Ok(2));
        assert_eq!(eventual.get(), (&"c", 2));
    }

    #[test]
    fn replace_if_mismatch_returns_the_value_unchanged() {
        let mut eventual = EventualValue::new(String::from("a"));
        eventual.set(String::from("b"));
        assert_eq!(
            eventual.replace_if(0, String::from("rejected")),
            Err(String::from("rejected"))
        );
        assert_eq!(eventual.get(), (&String::from("b"), 1));
        assert_eq!(
            eventual.replace_if(99, String::from("also rejected")),
            Err(String::from("also rejected"))
        );
        assert_eq!(eventual.cursor(), 1);
    }
}
