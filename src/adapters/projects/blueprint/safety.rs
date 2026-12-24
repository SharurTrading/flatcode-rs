//! Rules that stop a generated app from panicking, wrapping a number, hiding a failure or never finishing.
use std::{fmt::Write as _, fs, io, path::Path};

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use super::super::snapshot::invalid;
use super::render::Project;
use crate::domain::blueprint::Blueprint;

/// Banned everywhere except in tests.
const ENDINGS: &[&str] = &[
    "empty_loop",
    "exit",
    "expect_used",
    "infinite_loop",
    "panic",
    "unimplemented",
    "unreachable",
    "unwrap_used",
];

/// Banned in application code, but not in its tests.
const APPLICATION: &[&str] = &[
    "arithmetic_side_effects",
    "cast_possible_truncation",
    "cast_possible_wrap",
    "cast_sign_loss",
    "disallowed_macros",
    "disallowed_methods",
    "indexing_slicing",
    "significant_drop_in_scrutinee",
    "string_slice",
    "wildcard_enum_match_arm",
];

/// Catalog components justify these beside each use, with their own tests.
const COMPONENTS: &[&str] = &[
    "cast_possible_truncation",
    "cast_possible_wrap",
    "cast_sign_loss",
    "disallowed_macros",
    "disallowed_methods",
    "indexing_slicing",
    "string_slice",
    "wildcard_enum_match_arm",
];

/// Lints a crate root turns on for application code alone, so tests may still use them.
const TESTS_MAY_USE: &[&str] = &["disallowed_macros", "disallowed_methods"];

/// Banned once the code should be finished. Starters use it.
pub(super) const UNFINISHED: &[&str] = &["-D", "clippy::todo"];

const INTEGERS: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];

fn clippy_settings(plan: &Blueprint) -> String {
    let mut text = String::from(
        "allow-unwrap-in-tests = true\nallow-expect-in-tests = true\nallow-panic-in-tests = true\ndisallowed-methods = [\n",
    );
    let mut ban = |path: &str, reason: &str| {
        let _ = writeln!(text, "    {{ path = \"{path}\", reason = \"{reason}\" }},");
    };
    for path in ["std::process::abort", "std::panic::catch_unwind"] {
        ban(path, "Return an error");
    }
    for path in ["std::iter::Iterator::sum", "std::iter::Iterator::product"] {
        ban(
            path,
            "It can overflow. Use try_fold with checked arithmetic",
        );
    }
    for path in ["slice::split_at", "str::split_at"] {
        ban(path, "It can panic. Use split_at_checked");
    }
    for integer in INTEGERS {
        ban(
            &format!("{integer}::pow"),
            "It can overflow. Use checked_pow",
        );
        if integer.starts_with('i') {
            ban(
                &format!("{integer}::abs"),
                "It can overflow. Use checked_abs",
            );
        }
    }
    let hidden = "It hides a failure. Return the error or None";
    for method in ["unwrap_or", "unwrap_or_default"] {
        ban(&format!("std::result::Result::{method}"), hidden);
    }
    // A plan with [defaults] says which missing rows read as a starting value.
    if plan.defaults.is_empty() {
        ban("std::option::Option::unwrap_or_default", hidden);
    }
    text.push_str("]\ndisallowed-macros = [\n");
    for name in ["assert", "assert_eq", "assert_ne"] {
        for prefix in ["", "debug_"] {
            let _ = writeln!(
                text,
                "    {{ path = \"std::{prefix}{name}\", reason = \"It stops the app. Return an error\" }},"
            );
        }
    }
    text.push_str("]\n");
    text
}

pub(super) fn settings(project: &mut Project, plan: &Blueprint, manifest: &mut String) {
    manifest.push_str("\n[lints.clippy]\n");
    for name in TESTS_MAY_USE {
        let _ = writeln!(manifest, "{name} = \"allow\"");
    }
    for name in ENDINGS {
        let _ = writeln!(manifest, "{name} = \"deny\"");
    }
    project.add("clippy.toml", clippy_settings(plan));
}

/// Attributes for a crate root that holds application code.
pub(super) fn crate_rule() -> String {
    let mut rules = String::new();
    for rule in APPLICATION {
        let _ = writeln!(rules, "#![cfg_attr(not(test), deny(clippy::{rule}))]");
    }
    rules
}

/// Attribute for the generated components module.
pub(super) fn component_exception() -> String {
    let rules: Vec<_> = COMPONENTS
        .iter()
        .map(|rule| format!("clippy::{rule}"))
        .collect();
    format!("#![allow({})]\n", rules.join(", "))
}

/// Whether an attribute's tokens relax a lint, directly or through `cfg_attr`.
fn relaxes(attribute: TokenStream) -> bool {
    let mut conditional = false;
    for token in attribute {
        match token {
            TokenTree::Ident(name) if name == "allow" || name == "expect" => return true,
            TokenTree::Ident(name) => conditional |= name == "cfg_attr",
            TokenTree::Group(group) if conditional => return relaxes(group.stream()),
            TokenTree::Group(_) | TokenTree::Punct(_) | TokenTree::Literal(_) => {}
        }
    }
    false
}

/// Line of the first attribute that switches off a check, including inside a macro.
fn relaxed_line(tokens: TokenStream) -> Option<usize> {
    let mut attribute = false;
    for token in tokens {
        match token {
            TokenTree::Punct(mark) => {
                attribute = mark.as_char() == '#' || (attribute && mark.as_char() == '!');
            }
            TokenTree::Group(group) => {
                let line = group.span_open().start().line;
                if attribute && group.delimiter() == Delimiter::Bracket && relaxes(group.stream()) {
                    return Some(line);
                }
                attribute = false;
                if let Some(line) = relaxed_line(group.stream()) {
                    return Some(line);
                }
            }
            TokenTree::Ident(_) | TokenTree::Literal(_) => attribute = false,
        }
    }
    None
}

/// Refuse application code that switches a check off for itself.
pub(super) fn unchanged(project: &Project, root: &Path) -> io::Result<()> {
    let mut folders = vec![root.join("src")];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let name = path
                .strip_prefix(root)
                .map_err(io::Error::other)?
                .to_string_lossy()
                .replace('\\', "/");
            if project.managed.contains_key(&name) {
                continue;
            }
            let tokens = fs::read_to_string(&path)?
                .parse()
                .map_err(|error| invalid(format!("{name}: {error}")))?;
            if let Some(line) = relaxed_line(tokens) {
                return Err(invalid(format!(
                    "{name}:{line} switches off a check. Remove the allow or expect attribute and fix what it hides."
                )));
            }
        }
    }
    Ok(())
}
