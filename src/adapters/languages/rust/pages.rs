use crate::application::Bindings;
use std::fmt;

/// A binding cannot be rendered as an unambiguous Rust identifier.
#[derive(Debug, PartialEq, Eq)]
pub enum RenderError {
    /// A name is outside the supported identifier syntax or reserved.
    InvalidName(String),
    /// Two binding roles have the same name.
    Collision(String),
}

impl fmt::Display for RenderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidName(name) => write!(formatter, "unsupported Rust binding name {name:?}"),
            Self::Collision(name) => write!(formatter, "Rust binding name {name:?} is repeated"),
        }
    }
}

impl std::error::Error for RenderError {}

// Include reserved keywords from earlier editions and names used by the generated checks.
const RESERVED_NAMES: &[&str] = &[
    "as",
    "break",
    "const",
    "continue",
    "crate",
    "else",
    "enum",
    "extern",
    "false",
    "fn",
    "for",
    "if",
    "impl",
    "in",
    "let",
    "loop",
    "match",
    "mod",
    "move",
    "mut",
    "pub",
    "ref",
    "return",
    "self",
    "static",
    "struct",
    "super",
    "trait",
    "true",
    "type",
    "unsafe",
    "use",
    "where",
    "while",
    "async",
    "await",
    "dyn",
    "abstract",
    "become",
    "box",
    "do",
    "final",
    "gen",
    "macro",
    "override",
    "priv",
    "try",
    "typeof",
    "unsized",
    "virtual",
    "yield",
    "union",
    "safe",
    "raw",
    "bool",
    "char",
    "str",
    "f32",
    "f64",
    "i8",
    "i16",
    "i32",
    "i64",
    "i128",
    "isize",
    "u8",
    "u16",
    "u32",
    "u64",
    "u128",
    "usize",
    "std",
    "core",
    "alloc",
    "tests",
    "main",
    "calculate",
    "divide",
    "divisors",
    "samples",
    "sample_n",
    "sample_d",
    "wide_dividend",
    "wide_divisor",
    "wide_quotient",
    "lower_bound",
    "upper_bound",
    "next_quotient",
    "raw_divisor",
    "raw_dividend",
    "quotient_bounds_hold",
    "caller_rejects_zero",
];

fn is_supported_name(name: &str) -> bool {
    // Compact identifiers keep the generated source legible without a formatter subprocess.
    let mut bytes = name.bytes();
    name.len() <= 40
        && bytes.next().is_some_and(|byte| byte.is_ascii_lowercase())
        && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
        && !RESERVED_NAMES.contains(&name)
}

fn check_names(names: [&str; 4]) -> Result<(), RenderError> {
    for (index, name) in names.iter().enumerate() {
        if !is_supported_name(name) {
            return Err(RenderError::InvalidName((*name).to_owned()));
        }
        if names[..index].contains(name) {
            return Err(RenderError::Collision((*name).to_owned()));
        }
    }
    Ok(())
}

/// Render the floor division implementation, contract, executable example and tests.
///
/// # Errors
///
/// Returns an error for repeated names or names outside the supported Rust identifiers
/// (ASCII lowercase snake case, up to 40 characters, excluding reserved names).
pub fn render_pages(bindings: &Bindings) -> Result<String, RenderError> {
    let Bindings {
        function,
        dividend,
        divisor,
        quotient,
    } = bindings;
    check_names([function, dividend, divisor, quotient])?;
    let declaration =
        format!("pub fn {function}({dividend}: u64, {divisor}: NonZeroU64) -> u64 {{");
    let declaration = if declaration.len() <= 100 {
        declaration
    } else {
        format!("pub fn {function}(\n    {dividend}: u64,\n    {divisor}: NonZeroU64,\n) -> u64 {{")
    };

    Ok(format!(
        r#"//! Bound floor division operation and its executable checks.

use std::num::NonZeroU64;

/// Returns the number of complete groups of `{divisor}` in `{dividend}`.
///
/// The caller must reject a zero `{divisor}` before calling this function.
/// For the returned `{quotient}`, both inequalities hold over mathematical integers.
///
/// `{quotient} * {divisor} <= {dividend} < ({quotient} + 1) * {divisor}`.
///
/// # Examples
///
/// ```
/// use floor_div_preview::{function};
/// use std::num::NonZeroU64;
///
/// let calculate = |{dividend}, raw_divisor| -> Result<u64, &'static str> {{
///     let {divisor} = NonZeroU64::new(raw_divisor).ok_or("divisor must be positive")?;
///     Ok({function}({dividend}, {divisor}))
/// }};
/// let {quotient} = calculate(13, 6);
/// assert_eq!({quotient}, Ok(2));
/// assert_eq!(calculate(13, 0), Err("divisor must be positive"));
/// ```
#[must_use]
{declaration}
    {dividend} / {divisor}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn quotient_bounds_hold() -> Result<(), &'static str> {{
        let samples = [
            0,
            1,
            2,
            5,
            6,
            7,
            12,
            13,
            u64::MAX.saturating_sub(1),
            u64::MAX,
        ];
        let divide = {function};
        for sample_n in samples {{
            for sample_d in samples.into_iter().filter_map(NonZeroU64::new) {{
                let {quotient} = divide(sample_n, sample_d);
                let wide_dividend = u128::from(sample_n);
                let wide_divisor = u128::from(sample_d.get());
                let wide_quotient = u128::from({quotient});
                let lower_bound = wide_quotient
                    .checked_mul(wide_divisor)
                    .ok_or("lower bound overflow")?;
                let upper_bound = wide_quotient
                    .checked_add(1)
                    .and_then(|next_quotient| next_quotient.checked_mul(wide_divisor))
                    .ok_or("upper bound overflow")?;
                assert!(lower_bound <= wide_dividend);
                assert!(wide_dividend < upper_bound);
            }}
        }}
        Ok(())
    }}

    #[test]
    fn caller_rejects_zero() {{
        let divide = {function};
        let calculate = |raw_dividend, raw_divisor| -> Result<u64, &'static str> {{
            let sample_d = NonZeroU64::new(raw_divisor).ok_or("divisor must be positive")?;
            Ok(divide(raw_dividend, sample_d))
        }};
        assert_eq!(calculate(0, 6), Ok(0));
        assert_eq!(calculate(12, 6), Ok(2));
        assert_eq!(calculate(13, 6), Ok(2));
        assert_eq!(calculate(u64::MAX, 1), Ok(u64::MAX));
        assert_eq!(calculate(13, 0), Err("divisor must be positive"));
    }}
}}
"#
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bindings() -> Bindings {
        Bindings {
            function: "full_pages_for_items".to_owned(),
            dividend: "item_count".to_owned(),
            divisor: "page_size".to_owned(),
            quotient: "pages".to_owned(),
        }
    }

    #[test]
    fn bound_preview_contains_contract_and_checks() -> Result<(), RenderError> {
        let source = render_pages(&bindings())?;
        assert!(source.contains(
            "pub fn full_pages_for_items(item_count: u64, page_size: NonZeroU64) -> u64"
        ));
        assert!(source.contains("item_count / page_size"));
        assert!(source.contains("pages * page_size <= item_count < (pages + 1) * page_size"));
        assert!(source.contains("assert_eq!(pages, Ok(2));"));
        assert!(source.contains("let pages = divide(sample_n, sample_d);"));
        assert!(source.contains("assert!(lower_bound <= wide_dividend);"));
        assert!(source.contains("assert!(wide_dividend < upper_bound);"));
        assert_eq!(source, render_pages(&bindings())?);
        Ok(())
    }

    #[test]
    fn rejects_colliding_names() {
        let mut names = bindings();
        names.divisor = names.dividend.clone();
        assert_eq!(
            render_pages(&names),
            Err(RenderError::Collision("item_count".to_owned()))
        );
    }

    #[test]
    fn rejects_names_that_could_change_the_source() {
        for name in [
            "", "123", "unsafe", "gen", "tests", "r#type", "foo;", "a\nb", "_", "a b", "Ünvalid",
        ] {
            let names = Bindings {
                function: name.to_owned(),
                ..bindings()
            };
            assert_eq!(
                render_pages(&names),
                Err(RenderError::InvalidName(name.to_owned()))
            );
        }
    }
}
