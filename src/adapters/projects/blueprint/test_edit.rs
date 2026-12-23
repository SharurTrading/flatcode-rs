//! Narrow edits to standalone application test modules.
use super::{edit::checked_body, sync};
use std::{collections::BTreeSet, fmt::Write as _, path::Path};
use syn::{Item, ItemFn, ext::IdentExt as _, spanned::Spanned as _};

fn plain_test(function: &ItemFn) -> bool {
    let sig = &function.sig;
    matches!(&function.attrs[..], [attr] if matches!(&attr.meta, syn::Meta::Path(path) if path.is_ident("test")))
        && matches!(function.vis, syn::Visibility::Inherited)
        && sig.inputs.is_empty()
        && sig.generics.params.is_empty()
        && sig.unsafety.is_none()
        && sig.asyncness.is_none()
        && sig.constness.is_none()
        && sig.abi.is_none()
        && sig.variadic.is_none()
}

fn append(text: &str, file: &syn::File, input: &str) -> Result<String, String> {
    let mut names: BTreeSet<_> = file
        .items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(f) => Some(f.sig.ident.unraw().to_string()),
            _ => None,
        })
        .collect();
    let additions = syn::parse_str::<syn::File>(input).map_err(|e| e.to_string())?;
    if !additions.attrs.is_empty() || additions.items.is_empty() {
        return Err("supply one or more #[test] functions".into());
    }
    for item in &additions.items {
        let Item::Fn(f) = item else {
            return Err("only test functions may be added".into());
        };
        if !plain_test(f) || f.block.stmts.is_empty() {
            return Err("expected a nonempty plain #[test] fn name()".into());
        }
        if !names.insert(f.sig.ident.unraw().to_string()) {
            return Err(format!("duplicate function {}", f.sig.ident));
        }
    }
    Ok(format!("{text}\n{}\n", input.trim()))
}

fn overview(text: &str, file: &syn::File, selected: Option<&ItemFn>) -> Result<String, String> {
    let mut out = String::new();
    for item in &file.items {
        let span = match item {
            Item::Use(_) => item.span(),
            Item::Fn(f) if f.attrs.iter().any(|attr| attr.path().is_ident("test")) => {
                if selected.is_none() {
                    let _ = writeln!(out, "test {}", f.sig.ident);
                }
                continue;
            }
            Item::Fn(f) => f.sig.span(),
            _ => continue,
        };
        let line = text
            .get(span.byte_range())
            .ok_or("invalid test context span")?;
        let _ = writeln!(
            out,
            "{}",
            line.split_whitespace().collect::<Vec<_>>().join(" ")
        );
    }
    if let Some(f) = selected {
        out.push_str(text.get(f.span().byte_range()).ok_or("invalid test span")?);
    }
    Ok(out)
}

pub(super) fn edit(
    root: &Path,
    path: &str,
    text: &str,
    name: Option<&str>,
    replacement: Option<(&str, &str)>,
) -> Result<String, String> {
    if !path.ends_with("/tests.rs") {
        return Err("select an application tests.rs file".into());
    }
    let file = syn::parse_str::<syn::File>(text).map_err(|e| e.to_string())?;
    let selected = if let Some(name) = name {
        let mut matches = file.items.iter().filter_map(|item| match item {
            Item::Fn(f) if f.sig.ident == name => Some(f),
            _ => None,
        });
        let f = matches.next().ok_or("unknown test")?;
        if matches.next().is_some() || !plain_test(f) {
            return Err("select one plain #[test] function".into());
        }
        Some(f)
    } else {
        None
    };
    let version =
        sync::digest(format!("tests\0{path}\0{}\0{text}", name.unwrap_or_default()).as_bytes());
    let Some((expected, input)) = replacement else {
        return Ok(format!("{version}\n{}", overview(text, &file, selected)?));
    };
    if version != expected {
        return Err("stale test edit, inspect again".into());
    }
    let updated = if let Some(f) = selected {
        let (body, block) = checked_body(input, text, f)?;
        if block.stmts.is_empty() {
            return Err("a replacement test body cannot be empty".into());
        }
        let mut updated = text.to_owned();
        updated.replace_range(f.block.span().byte_range(), body);
        updated
    } else {
        append(text, &file, super::edit::rust_source(input)?)?
    };
    syn::parse_str::<syn::File>(&updated).map_err(|e| e.to_string())?;
    sync::replace_source(root, path, text, &updated).map_err(|e| e.to_string())?;
    Ok(format!("updated {path}"))
}
