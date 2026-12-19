use std::io;

use super::snapshot::invalid;

const CATALOG_CRATE: &str = "app_components::";
const TEST_MODULE: &str = "\n#[cfg(test)]\nmod tests {\n";
const TEST_ATTRIBUTE: &str = "    #[test]\n";

pub(super) fn portable(source: &str, module: &str) -> io::Result<(String, bool)> {
    let Some((before_import, _)) = source.split_once(CATALOG_CRATE) else {
        return Ok((source.to_owned(), false));
    };
    let unsupported = || invalid(format!("unsupported caller example for {module}"));
    let (before_body, import) = before_import.rsplit_once('\n').ok_or_else(unsupported)?;
    let (before_example, fence) = before_body.rsplit_once('\n').ok_or_else(unsupported)?;
    let doc = match (fence, import) {
        ("//! ```rust" | "//! ```", "//! use ") => "//!",
        ("/// ```rust" | "/// ```", "/// use ") => "///",
        _ => return Err(unsupported()),
    };
    let body = source
        .strip_prefix(before_body)
        .and_then(|rest| rest.strip_prefix('\n'))
        .ok_or_else(unsupported)?;
    let (body, after_example) = body
        .split_once(&format!("{doc} ```\n"))
        .ok_or_else(unsupported)?;
    if after_example.contains(CATALOG_CRATE) {
        return Err(unsupported());
    }

    let test = caller_test(body, doc, module)?;
    let (implementation, tests) = after_example
        .split_once(TEST_MODULE)
        .ok_or_else(unsupported)?;
    let (imports, cases) = tests.split_once(TEST_ATTRIBUTE).ok_or_else(unsupported)?;
    if !imports
        .lines()
        .all(|line| line.is_empty() || line.starts_with("    use "))
    {
        return Err(unsupported());
    }
    let docs = before_example
        .strip_suffix(&format!("\n{doc}"))
        .unwrap_or(before_example);
    let rendered =
        format!("{docs}\n{implementation}{TEST_MODULE}{imports}\n{test}\n{TEST_ATTRIBUTE}{cases}");
    Ok((rendered, true))
}

fn caller_test(body: &str, doc: &str, module: &str) -> io::Result<String> {
    let unsupported = || invalid(format!("unsupported caller example body for {module}"));
    let mut lines = body
        .lines()
        .map(|line| {
            let line = line.strip_prefix(doc).ok_or_else(unsupported)?;
            Ok(line.strip_prefix(' ').unwrap_or(line))
        })
        .collect::<io::Result<Vec<_>>>()?;
    let last = lines.last_mut().ok_or_else(unsupported)?;
    let returns = match *last {
        "Ok::<(), &str>(())" => " -> Result<(), &'static str>",
        "# Ok::<(), Box<dyn std::error::Error>>(())" => {
            *last = "Ok::<(), Box<dyn std::error::Error>>(())";
            " -> Result<(), Box<dyn std::error::Error>>"
        }
        _ => "",
    };

    let path = format!("{CATALOG_CRATE}{module}::");
    let mut test = format!("    #[test]\n    fn caller_example(){returns} {{\n");
    for line in lines {
        if line.trim_start().starts_with('#') || (returns.is_empty() && line.contains('?')) {
            return Err(unsupported());
        }
        // Catalog path references occupy ordinary code, never strings or comments.
        if line.contains(CATALOG_CRATE)
            && (line.contains(['\'', '"'])
                || line.contains("//")
                || line.contains("/*")
                || line.contains("*/"))
        {
            return Err(unsupported());
        }
        let line = line.replace(&path, "super::");
        if line.contains(CATALOG_CRATE) {
            return Err(unsupported());
        }
        if !line.is_empty() {
            test.push_str("        ");
            test.push_str(&line);
        }
        test.push('\n');
    }
    test.push_str("    }\n");
    Ok(test)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = r"//! Component documentation.
//!
//! ```rust
//! use app_components::sample::value;
//! assert_eq!(value(), app_components::sample::expected());
//! ```

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn original_case() {
        assert_eq!(value(), 1);
    }
}
";

    #[test]
    fn modules_without_catalog_examples_remain_identical() -> io::Result<()> {
        let source = "//! Component documentation.\n";
        assert_eq!(portable(source, "sample")?, (source.to_owned(), false));
        Ok(())
    }

    #[test]
    fn caller_assertions_are_transferred_into_the_required_test_module() -> io::Result<()> {
        let (converted, found) = portable(EXAMPLE, "sample")?;
        assert!(found);
        assert!(converted.starts_with("//! Component documentation.\n\n"));
        assert!(converted.contains("    fn caller_example() {\n        use super::value;\n"));
        assert!(converted.contains("        assert_eq!(value(), super::expected());\n"));
        assert!(converted.contains("    fn original_case() {\n        assert_eq!(value(), 1);\n"));
        assert!(!converted.contains(CATALOG_CRATE));
        Ok(())
    }

    #[test]
    fn fallible_examples_keep_the_rustdoc_return_type() -> io::Result<()> {
        for (tail, return_type) in [
            ("Ok::<(), &str>(())", "Result<(), &'static str>"),
            (
                "# Ok::<(), Box<dyn std::error::Error>>(())",
                "Result<(), Box<dyn std::error::Error>>",
            ),
        ] {
            let source = EXAMPLE
                .replace("//! ```rust", "//! ```")
                .replace("//!", "///")
                .replace(
                    "/// assert_eq!(value(), app_components::sample::expected());",
                    &format!(
                        "/// assert_eq!(value()?, app_components::sample::expected());\n/// {tail}"
                    ),
                );
            let (converted, found) = portable(&source, "sample")?;
            assert!(found);
            assert!(converted.contains(&format!("fn caller_example() -> {return_type}")));
            assert!(converted.contains(tail.trim_start_matches("# ")));
            assert!(converted.contains("assert_eq!(value()?, super::expected());"));
        }
        Ok(())
    }

    #[test]
    fn unsupported_examples_cannot_be_dropped() {
        for source in [
            EXAMPLE.replace("```rust", "```ignore"),
            EXAMPLE.replace(
                "app_components::sample::expected",
                "app_components::other::expected",
            ),
            EXAMPLE.replace("//! ```\n", ""),
            EXAMPLE.replace("//! ```\n", "//! # fn main() {}\n//! ```\n"),
            EXAMPLE.replace("mod tests {", "mod other {"),
        ] {
            assert!(portable(&source, "sample").is_err());
        }
    }
}
