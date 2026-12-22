//! A setting whose value can only ever hold values that passed validation.

use std::fmt;

/// A value rejected by a setting validator, returned with the validator error.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidSetting<T, E> {
    value: T,
    error: E,
}

impl<T, E> InvalidSetting<T, E> {
    /// Borrows the rejected value.
    #[must_use]
    pub const fn value(&self) -> &T {
        &self.value
    }

    /// Borrows the validation error.
    #[must_use]
    pub const fn error(&self) -> &E {
        &self.error
    }

    /// Splits the error into the rejected value and the validation error.
    #[must_use]
    pub fn into_parts(self) -> (T, E) {
        (self.value, self.error)
    }
}

impl<T, E> fmt::Display for InvalidSetting<T, E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("setting value failed validation")
    }
}

impl<T: fmt::Debug, E: fmt::Debug + fmt::Display> std::error::Error for InvalidSetting<T, E> {}

/// A configuration value guarded by a validation function.
///
/// The initial value is validated at construction. A rejected update keeps
/// the current value and returns the candidate inside the error, so the
/// caller can report or retry with the same owned value.
///
/// ```
/// use app_components::validated_setting::ValidatedSetting;
/// fn positive(value: &u32) -> Result<(), &'static str> {
///     if *value > 0 { Ok(()) } else { Err("must be positive") }
/// }
/// let mut setting = ValidatedSetting::new(3, positive).expect("3 is valid");
/// assert_eq!(setting.try_set(0).expect_err("0 is invalid").into_parts(), (0, "must be positive"));
/// assert_eq!(*setting.get(), 3);
/// ```
#[derive(Debug)]
pub struct ValidatedSetting<T, E> {
    value: T,
    validate: fn(&T) -> Result<(), E>,
}

impl<T, E> ValidatedSetting<T, E> {
    /// Creates a setting after validating the initial value.
    ///
    /// # Errors
    /// Returns the initial value and the validation error if it is invalid.
    pub fn new(
        initial: T,
        validate: fn(&T) -> Result<(), E>,
    ) -> Result<Self, InvalidSetting<T, E>> {
        match validate(&initial) {
            Ok(()) => Ok(Self {
                value: initial,
                validate,
            }),
            Err(error) => Err(InvalidSetting {
                value: initial,
                error,
            }),
        }
    }

    /// Borrows the current validated value.
    #[must_use]
    pub const fn get(&self) -> &T {
        &self.value
    }

    /// Replaces the value after validation, returning the previous value.
    ///
    /// # Errors
    /// Returns the candidate and the validation error, keeping the current
    /// value unchanged, if the candidate is invalid.
    pub fn try_set(&mut self, new_value: T) -> Result<T, InvalidSetting<T, E>> {
        let validate = self.validate;
        match validate(&new_value) {
            Ok(()) => Ok(std::mem::replace(&mut self.value, new_value)),
            Err(error) => Err(InvalidSetting {
                value: new_value,
                error,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_valid_initial_value_at_boundary() {
        let setting = ValidatedSetting::new(100, at_most_hundred).expect("boundary is valid");
        assert_eq!(*setting.get(), 100);
    }

    #[test]
    fn rejects_invalid_initial_value_and_returns_it() {
        let rejected =
            ValidatedSetting::new(101, at_most_hundred).expect_err("above the boundary is invalid");

        assert_eq!(*rejected.value(), 101);
        assert_eq!(*rejected.error(), "above 100");
        assert_eq!(rejected.into_parts(), (101, "above 100"));
    }

    #[test]
    fn valid_update_returns_previous_value() {
        let mut setting = ValidatedSetting::new(10, at_most_hundred).expect("valid initial");

        let previous = setting.try_set(42).expect("valid update");

        assert_eq!(previous, 10);
        assert_eq!(*setting.get(), 42);
    }

    #[test]
    fn invalid_update_keeps_current_and_returns_candidate() {
        let mut setting =
            ValidatedSetting::new(String::from("ok"), non_empty).expect("valid initial");

        let rejected = setting
            .try_set(String::new())
            .expect_err("empty is invalid");

        assert_eq!(setting.get(), "ok");
        assert_eq!(rejected.into_parts(), (String::new(), "empty"));
        assert_eq!(setting.get(), "ok");
    }

    #[test]
    fn setting_usable_after_rejected_update() {
        let mut setting = ValidatedSetting::new(1, at_most_hundred).expect("valid initial");
        let rejected = setting.try_set(500).expect_err("invalid update");
        assert_eq!(rejected.into_parts(), (500, "above 100"));

        let previous = setting.try_set(2).expect("later valid update");

        assert_eq!(previous, 1);
        assert_eq!(*setting.get(), 2);
    }

    #[test]
    fn error_display_names_validation_failure() {
        let rejected = ValidatedSetting::new(101, at_most_hundred).expect_err("invalid initial");
        assert!(rejected.to_string().contains("validation"));
    }

    #[allow(
        clippy::trivially_copy_pass_by_ref,
        reason = "The generic callback accepts a reference to the stored type."
    )]
    fn at_most_hundred(value: &u32) -> Result<(), &'static str> {
        if *value <= 100 {
            Ok(())
        } else {
            Err("above 100")
        }
    }

    #[allow(
        clippy::ptr_arg,
        reason = "The generic callback accepts a reference to the stored type."
    )]
    fn non_empty(value: &String) -> Result<(), &'static str> {
        if value.is_empty() {
            Err("empty")
        } else {
            Ok(())
        }
    }
}
