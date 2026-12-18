//! Apply only compiler-identified attribute insertions to a disposable copy.

use std::{collections::BTreeMap, fs, io};

use serde_json::Value;

use crate::application::transactions::Library;

use super::{files, library, snapshot::invalid, toolchain::Toolchain};

const SOURCE: &str = "src/submission.rs";

pub(super) fn suggest(path: &str, modules: Option<&Library>) -> io::Result<String> {
    let mut source = fs::read_to_string(path)?;
    let workspace = tempfile::tempdir()?;
    let root = workspace.path();
    fs::write(root.join("rust-toolchain.toml"), files::TOOLCHAIN)?;
    fs::write(root.join("Cargo.lock"), files::DEPENDENCIES)?;
    let dependency = if let Some(modules) = modules {
        let component_dir = root.join("components");
        let src = component_dir.join("src");
        fs::create_dir_all(&src)?;
        fs::write(
            component_dir.join("Cargo.toml"),
            library::materialize(&src, modules)?,
        )?;
        r#"app_components = { path = "components" }"#
    } else {
        ""
    };
    fs::write(
        root.join("Cargo.toml"),
        format!(
            r#"[package]
name = "candidate"
version = "0.0.0"
edition = "2024"
[workspace]
exclude = ["components"]
[dependencies]
{dependency}
"#
        ),
    )?;
    fs::create_dir(root.join("src"))?;
    fs::write(root.join("src/lib.rs"), "pub mod submission;\n")?;
    let tools = Toolchain::open(root)?;
    fs::write(root.join(SOURCE), &source)?;
    let edits = suggestions(&tools, &source, "--force-warn=clippy::must_use_candidate")?;
    if !edits.is_empty() {
        for (offset, text) in edits.into_iter().rev() {
            source.insert_str(offset, &text);
        }
        fs::write(root.join(SOURCE), &source)?;
        if !suggestions(&tools, &source, "-Dclippy::must_use_candidate")?.is_empty() {
            return Err(invalid("suggestion did not resolve the lint"));
        }
    }
    Ok(source)
}

fn suggestions(
    tools: &Toolchain<'_>,
    source: &str,
    lint: &str,
) -> io::Result<BTreeMap<usize, String>> {
    let output = tools
        .command("cargo")
        .args([
            "clippy",
            "--offline",
            "--lib",
            "--no-deps",
            "--message-format=json",
            "--",
            lint,
        ])
        .output()?;
    let mut edits = BTreeMap::new();
    for line in output
        .stdout
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
    {
        let record: Value = serde_json::from_slice(line)?;
        if record["reason"] != "compiler-message" {
            continue;
        }
        let diagnostic = &record["message"];
        if diagnostic["code"]["code"] != "clippy::must_use_candidate" {
            if diagnostic["level"] == "error" {
                return Err(invalid(
                    diagnostic["rendered"]
                        .as_str()
                        .unwrap_or("compilation failed"),
                ));
            }
            continue;
        }
        let mut spans = diagnostic["children"]
            .as_array()
            .into_iter()
            .flatten()
            .flat_map(|child| child["spans"].as_array().into_iter().flatten())
            .filter(|span| span["suggested_replacement"].is_string());
        let (Some(span), None) = (spans.next(), spans.next()) else {
            return Err(invalid("expected a single must-use suggestion"));
        };
        let (offset, text) = insertion(span, source)?;
        if edits.insert(offset, text).is_some() {
            return Err(invalid("ambiguous must-use suggestions"));
        }
    }
    if !output.status.success() {
        return Err(io::Error::other(
            String::from_utf8_lossy(&output.stderr).into_owned(),
        ));
    }
    Ok(edits)
}

fn insertion(span: &Value, source: &str) -> io::Result<(usize, String)> {
    let offset = span["byte_start"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .ok_or_else(|| invalid("invalid insertion offset"))?;
    let suffix = source
        .get(offset..)
        .ok_or_else(|| invalid("invalid source boundary"))?;
    if span["file_name"] != SOURCE
        || span["byte_start"] != span["byte_end"]
        || span["suggestion_applicability"] != "MachineApplicable"
        || !span["expansion"].is_null()
        || !suffix.starts_with("pub ")
    {
        return Err(invalid("unsupported must-use suggestion"));
    }
    let indent = source[..offset].rsplit('\n').next().unwrap_or_default();
    let expected = format!("#[must_use]\n{indent}");
    if !indent.chars().all(|c| matches!(c, ' ' | '\t')) || span["suggested_replacement"] != expected
    {
        return Err(invalid("unexpected attribute or indentation"));
    }
    let text = if source.contains("\r\n") {
        expected.replace('\n', "\r\n")
    } else {
        expected
    };
    Ok((offset, text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_exact_insertions_in_the_selected_source_are_eligible() {
        let source = "pub fn count() -> u32 { 1 }";
        let span = serde_json::json!({
            "byte_start":0, "byte_end":0, "file_name":SOURCE, "expansion":null,
            "suggestion_applicability":"MachineApplicable", "suggested_replacement":"#[must_use]\n"
        });
        assert_eq!(insertion(&span, source).expect("valid").0, 0);
        for (field, value) in [
            ("file_name", Value::from("src/lib.rs")),
            ("suggestion_applicability", Value::from("MaybeIncorrect")),
            ("byte_end", Value::from(1)),
            ("expansion", serde_json::json!({})),
            ("suggested_replacement", Value::from("#[allow(warnings)]\n")),
        ] {
            let mut invalid = span.clone();
            invalid[field] = value;
            assert!(insertion(&invalid, source).is_err());
        }
        assert!(insertion(&span, "fn private() {}").is_err());
    }
}
