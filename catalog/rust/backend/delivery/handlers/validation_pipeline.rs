//! Ordered validation over plain function pointers, collecting or short-circuiting.

/// One validation step: accepts a value or returns its error.
pub type Validator<T, E> = fn(&T) -> Result<(), E>;

/// Runs every validator in order and collects each error it returns.
///
/// Validators after a failure still run, so the result holds at most one
/// error per validator, in validator order. An empty result means valid.
#[must_use]
pub fn collect_validation_errors<T, E>(value: &T, validators: &[Validator<T, E>]) -> Vec<E> {
    validators
        .iter()
        .filter_map(|validator| validator(value).err())
        .collect()
}

/// Runs validators in order and stops at the first error.
///
/// Validators after the first failure do not run.
///
/// # Errors
/// Returns the first validator error encountered.
pub fn first_validation_error<T, E>(value: &T, validators: &[Validator<T, E>]) -> Result<(), E> {
    for validator in validators {
        validator(value)?;
    }
    Ok(())
}

/// Returns whether every validator accepts the value.
///
/// Stops at the first failing validator. No validators means valid.
#[must_use]
pub fn is_valid<T, E>(value: &T, validators: &[Validator<T, E>]) -> bool {
    validators.iter().all(|validator| validator(value).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy)]
    struct Signup {
        name: &'static str,
        age: u32,
        code: &'static str,
    }

    fn name_required(signup: &Signup) -> Result<(), &'static str> {
        if signup.name.is_empty() {
            Err("name required")
        } else {
            Ok(())
        }
    }

    fn adult_only(signup: &Signup) -> Result<(), &'static str> {
        if signup.age < 18 {
            Err("age below 18")
        } else {
            Ok(())
        }
    }

    fn code_is_short(signup: &Signup) -> Result<(), &'static str> {
        if signup.code.len() > 3 {
            Err("code too long")
        } else {
            Ok(())
        }
    }

    const ALL: &[Validator<Signup, &'static str>] = &[name_required, adult_only, code_is_short];

    const VALID: Signup = Signup {
        name: "ada",
        age: 36,
        code: "xy",
    };

    const INVALID: Signup = Signup {
        name: "",
        age: 12,
        code: "longcode",
    };

    #[test]
    fn collect_runs_every_validator_and_keeps_error_order() {
        assert_eq!(
            collect_validation_errors(&INVALID, ALL),
            vec!["name required", "age below 18", "code too long"]
        );
    }

    #[test]
    fn collect_skips_passing_validators_without_reordering() {
        let partial = Signup {
            name: "ada",
            age: 12,
            code: "longcode",
        };
        assert_eq!(
            collect_validation_errors(&partial, ALL),
            vec!["age below 18", "code too long"]
        );
    }

    #[test]
    fn collect_is_empty_for_a_valid_value() {
        assert_eq!(collect_validation_errors(&VALID, ALL), Vec::<&str>::new());
        assert_eq!(first_validation_error(&VALID, ALL), Ok(()));
        assert!(is_valid(&VALID, ALL));
    }

    #[test]
    fn first_error_stops_before_later_distinct_errors() {
        assert_eq!(first_validation_error(&INVALID, ALL), Err("name required"));
        let partial = Signup {
            name: "ada",
            age: 12,
            code: "longcode",
        };
        assert_eq!(first_validation_error(&partial, ALL), Err("age below 18"));
        assert!(!is_valid(&INVALID, ALL));
        assert!(!is_valid(&partial, ALL));
    }

    #[test]
    fn validator_order_decides_which_error_is_first() {
        let reversed: &[Validator<Signup, &'static str>] =
            &[code_is_short, adult_only, name_required];
        assert_eq!(
            first_validation_error(&INVALID, reversed),
            Err("code too long")
        );
        assert_eq!(
            collect_validation_errors(&INVALID, reversed),
            vec!["code too long", "age below 18", "name required"]
        );
    }

    #[test]
    fn no_validators_accepts_any_value() {
        let none: &[Validator<Signup, &'static str>] = &[];
        assert_eq!(
            collect_validation_errors(&INVALID, none),
            Vec::<&str>::new()
        );
        assert_eq!(first_validation_error(&INVALID, none), Ok(()));
        assert!(is_valid(&INVALID, none));
    }
}
