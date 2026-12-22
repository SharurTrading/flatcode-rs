//! Build a value, then validate it, keeping the value when validation fails.

use std::fmt;

/// Construction failed, or the constructed value failed validation.
#[derive(Debug)]
pub enum BuildValidatedError<T, E, V> {
    /// The create step failed; validation never ran.
    Create(E),
    /// Validation failed; the built value is returned for inspection or repair.
    Invalid {
        /// The value that failed validation.
        value: T,
        /// The validation failure.
        error: V,
    },
}

impl<T, E, V> BuildValidatedError<T, E, V> {
    /// Recovers the built value from a validation failure, if one was built.
    pub fn into_value(self) -> Option<T> {
        match self {
            Self::Create(_) => None,
            Self::Invalid { value, .. } => Some(value),
        }
    }

    /// Returns whether construction itself failed.
    #[must_use]
    pub const fn is_create_error(&self) -> bool {
        matches!(self, Self::Create(_))
    }
}

impl<T, E: fmt::Display, V: fmt::Display> fmt::Display for BuildValidatedError<T, E, V> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Create(error) => write!(formatter, "construction failed: {error}"),
            Self::Invalid { error, .. } => write!(formatter, "validation failed: {error}"),
        }
    }
}

impl<T: fmt::Debug, E: std::error::Error, V: std::error::Error> std::error::Error
    for BuildValidatedError<T, E, V>
{
}

/// Creates a value and validates it before handing it out.
///
/// Validation runs only after a successful create. When validation fails,
/// the built value travels back inside the error so the caller can inspect,
/// repair or discard it deliberately.
///
/// # Errors
/// Returns [`BuildValidatedError::Create`] when creation fails and
/// [`BuildValidatedError::Invalid`] when validation rejects the value.
///
/// ```
/// use app_components::build_validated::build_validated;
/// let built = build_validated(
///     || Ok::<_, &'static str>(String::from("ready")),
///     |value: &String| {
///         if value.is_empty() { Err("empty") } else { Ok(()) }
///     },
/// );
/// assert_eq!(built.ok().as_deref(), Some("ready"));
/// ```
pub fn build_validated<T, E, V>(
    create: impl FnOnce() -> Result<T, E>,
    validate: impl FnOnce(&T) -> Result<(), V>,
) -> Result<T, BuildValidatedError<T, E, V>> {
    let value = create().map_err(BuildValidatedError::Create)?;
    match validate(&value) {
        Ok(()) => Ok(value),
        Err(error) => Err(BuildValidatedError::Invalid { value, error }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn success_returns_the_validated_value() {
        let built = build_validated(
            || Ok::<_, &'static str>(String::from("ready")),
            |value: &String| {
                if value.is_empty() {
                    Err("empty")
                } else {
                    Ok(())
                }
            },
        );
        assert_eq!(built.ok().as_deref(), Some("ready"));
    }

    #[test]
    fn create_error_skips_validation() {
        let built = build_validated(
            || Err::<String, _>("no resource"),
            |_value: &String| Err::<(), _>("validator ran"),
        );
        let error = built.expect_err("creation failed");
        assert!(error.is_create_error());
        assert!(matches!(error, BuildValidatedError::Create("no resource")));
    }

    #[test]
    fn create_error_has_no_value_to_recover() {
        let built = build_validated(
            || Err::<u32, _>("no resource"),
            |_value: &u32| Ok::<(), &'static str>(()),
        );
        assert_eq!(built.expect_err("creation failed").into_value(), None);
    }

    #[test]
    fn invalid_value_travels_back_with_the_validation_error() {
        let built = build_validated(
            || Ok::<_, &'static str>(String::new()),
            |value: &String| {
                if value.is_empty() {
                    Err("empty")
                } else {
                    Ok(())
                }
            },
        );
        let error = built.expect_err("validation failed");
        assert!(!error.is_create_error());
        assert!(matches!(
            &error,
            BuildValidatedError::Invalid { value, error }
                if value.is_empty() && *error == "empty"
        ));
        assert_eq!(error.into_value().as_deref(), Some(""));
    }

    #[test]
    fn into_value_recovers_the_rejected_value() {
        let built = build_validated(
            || Ok::<_, &'static str>(41_u32),
            |value: &u32| {
                if *value == 42 {
                    Ok(())
                } else {
                    Err("wrong answer")
                }
            },
        );
        assert_eq!(built.expect_err("validation failed").into_value(), Some(41));
    }

    #[test]
    fn display_names_the_failed_stage() {
        let created: BuildValidatedError<u32, &str, &str> = BuildValidatedError::Create("boom");
        assert_eq!(created.to_string(), "construction failed: boom");
        let invalid: BuildValidatedError<u32, &str, &str> = BuildValidatedError::Invalid {
            value: 1,
            error: "nope",
        };
        assert_eq!(invalid.to_string(), "validation failed: nope");
    }
}
