//! Format a borrowed sequence of Display values with separators directly into the caller's formatter.

use std::fmt::{self, Display};

/// Borrowed sequence with separator-based display.
pub struct JoinedDisplay<'a, T> {
    items: &'a [T],
    separator: &'a str,
}

impl<'a, T> JoinedDisplay<'a, T> {
    /// Create a display adapter borrowing values and separators.
    #[must_use]
    pub const fn new(items: &'a [T], separator: &'a str) -> Self {
        Self { items, separator }
    }
}

impl<T: Display> Display for JoinedDisplay<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut items = self.items.iter();
        if let Some(first) = items.next() {
            first.fmt(f)?;
            for item in items {
                f.write_str(self.separator)?;
                item.fmt(f)?;
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_generic_display_values_without_outer_separators() {
        let values = [1, 20, 300];
        assert_eq!(
            format!("[{}]", JoinedDisplay::new(&values, ", ")),
            "[1, 20, 300]"
        );
        assert_eq!(
            JoinedDisplay::<u8>::new(&[], ",").to_string(),
            String::new()
        );
    }

    #[test]
    fn propagates_underlying_display_failure() {
        struct Broken;
        impl Display for Broken {
            fn fmt(&self, _: &mut fmt::Formatter<'_>) -> fmt::Result {
                Err(fmt::Error)
            }
        }
        let mut output = String::new();
        assert_eq!(
            fmt::write(
                &mut output,
                format_args!("{}", JoinedDisplay::new(&[Broken], ","))
            ),
            Err(fmt::Error)
        );
    }
}
