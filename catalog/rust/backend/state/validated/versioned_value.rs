//! Optimistically versioned value with compare-on-version updates.

use std::fmt;

/// A replacement value rejected because its expected version is stale.
#[derive(PartialEq, Eq)]
pub struct VersionConflict<T> {
    value: T,
    current_version: u64,
}

impl<T> VersionConflict<T> {
    /// Recovers the rejected replacement value.
    pub fn into_value(self) -> T {
        self.value
    }

    /// Returns the version the value actually has.
    #[must_use]
    pub fn current_version(&self) -> u64 {
        self.current_version
    }
}

impl<T> fmt::Debug for VersionConflict<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VersionConflict")
            .finish_non_exhaustive()
    }
}

impl<T> fmt::Display for VersionConflict<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("stale expected version")
    }
}

impl<T> std::error::Error for VersionConflict<T> {}

/// An update rejected because its expected version is stale.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StaleVersion {
    current_version: u64,
}

impl StaleVersion {
    /// Returns the version the value actually has.
    #[must_use]
    pub fn current_version(self) -> u64 {
        self.current_version
    }
}

impl fmt::Display for StaleVersion {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("stale expected version")
    }
}

impl std::error::Error for StaleVersion {}

/// A value plus a version that every successful update increments.
///
/// New values start at version 0. Updates must name the version they
/// based their change on, so a writer working from stale state is
/// rejected instead of silently overwriting a newer value.
#[derive(Debug)]
pub struct VersionedValue<T> {
    value: T,
    version: u64,
}

impl<T> VersionedValue<T> {
    /// Wraps a value at version 0.
    #[must_use]
    pub fn new(value: T) -> Self {
        Self { value, version: 0 }
    }

    /// Borrows the current value.
    #[must_use]
    pub fn get(&self) -> &T {
        &self.value
    }

    /// Returns the current version.
    #[must_use]
    pub fn version(&self) -> u64 {
        self.version
    }

    /// Unwraps into the value and its final version.
    #[must_use]
    pub fn into_inner(self) -> (T, u64) {
        (self.value, self.version)
    }

    /// Replaces the value if `expected_version` is current.
    ///
    /// On success returns the new version. Version overflow past
    /// `u64::MAX` is reported the same way and is practically
    /// unreachable, since it needs that many successful updates.
    ///
    /// # Errors
    /// Returns the rejected replacement value and the current version,
    /// leaving the stored value unchanged.
    pub fn update(
        &mut self,
        expected_version: u64,
        new_value: T,
    ) -> Result<u64, VersionConflict<T>> {
        let Some(next_version) = self.next_version(expected_version) else {
            return Err(VersionConflict {
                value: new_value,
                current_version: self.version,
            });
        };
        self.value = new_value;
        self.version = next_version;
        Ok(next_version)
    }

    /// Replaces the value with one derived from it if the version fits.
    ///
    /// `make` runs only after the version check passes. On success
    /// returns the new version.
    ///
    /// # Errors
    /// Returns the current version without calling `make` or changing
    /// the stored value.
    pub fn update_with(
        &mut self,
        expected_version: u64,
        make: impl FnOnce(&T) -> T,
    ) -> Result<u64, StaleVersion> {
        let Some(next_version) = self.next_version(expected_version) else {
            return Err(StaleVersion {
                current_version: self.version,
            });
        };
        self.value = make(&self.value);
        self.version = next_version;
        Ok(next_version)
    }

    fn next_version(&self, expected_version: u64) -> Option<u64> {
        if expected_version == self.version {
            self.version.checked_add(1)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn new_value_starts_at_version_zero() {
        let value = VersionedValue::new(String::from("draft"));
        assert_eq!(value.version(), 0);
        assert_eq!(value.get(), "draft");
        assert_eq!(value.into_inner(), (String::from("draft"), 0));
    }

    #[test]
    fn update_with_current_version_replaces_and_bumps() {
        let mut value = VersionedValue::new(1);
        assert_eq!(value.update(0, 2), Ok(1));
        assert_eq!(value.get(), &2);
        assert_eq!(value.update(1, 3), Ok(2));
        assert_eq!(value.get(), &3);
        assert_eq!(value.version(), 2);
    }

    #[test]
    fn stale_update_returns_value_and_preserves_state() {
        let mut value = VersionedValue::new(String::from("live"));
        assert_eq!(value.update(0, String::from("next")), Ok(1));
        let conflict = value
            .update(0, String::from("stale write"))
            .expect_err("version 0 is no longer current");
        assert_eq!(conflict.current_version(), 1);
        assert_eq!(conflict.into_value(), "stale write");
        assert_eq!(value.get(), "next");
        assert_eq!(value.version(), 1);
    }

    #[test]
    fn future_expected_version_is_also_a_conflict() {
        let mut value = VersionedValue::new(10);
        let conflict = value.update(5, 20).expect_err("version 5 never existed");
        assert_eq!(conflict.current_version(), 0);
        assert_eq!(conflict.into_value(), 20);
        assert_eq!(value.get(), &10);
    }

    #[test]
    fn update_with_derives_the_replacement_from_the_current_value() {
        let mut value = VersionedValue::new(vec![1]);
        let version = value
            .update_with(0, |current| {
                let mut next = current.clone();
                next.push(2);
                next
            })
            .expect("version 0 is current");
        assert_eq!(version, 1);
        assert_eq!(value.get(), &vec![1, 2]);
    }

    #[test]
    fn stale_update_with_never_runs_the_maker() {
        let mut value = VersionedValue::new(1);
        assert_eq!(value.update(0, 2), Ok(1));
        let maker_ran = Cell::new(false);
        let stale = value
            .update_with(0, |current| {
                maker_ran.set(true);
                *current
            })
            .expect_err("version 0 is stale");
        assert_eq!(stale.current_version(), 1);
        assert!(!maker_ran.get());
        assert_eq!(value.get(), &2);
        assert_eq!(value.version(), 1);
    }

    #[test]
    fn into_inner_reports_the_final_version() {
        let mut value = VersionedValue::new("a");
        assert_eq!(value.update(0, "b"), Ok(1));
        assert_eq!(value.update_with(1, |_| "c"), Ok(2));
        assert_eq!(value.into_inner(), ("c", 2));
    }
}
