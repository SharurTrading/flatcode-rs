//! Narrow edits to application test modules.
use super::{disk, edit::checked_body, sync};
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

fn inline_tests(file: &syn::File) -> Result<(&[Item], usize), String> {
    let mut modules = file.items.iter().filter_map(|item| match item {
        Item::Mod(module) if module.ident.unraw() == "tests" => Some(module),
        _ => None,
    });
    let module = modules
        .next()
        .ok_or("expected an inline #[cfg(test)] mod tests")?;
    if modules.next().is_some()
        || !matches!(&module.attrs[..], [attr] if attr.path().is_ident("cfg")
            && attr.parse_args::<syn::Ident>().is_ok_and(|arg| arg == "test"))
    {
        return Err("expected exactly one #[cfg(test)] mod tests".into());
    }
    let (brace, items) = module
        .content
        .as_ref()
        .ok_or("select the separate tests.rs file")?;
    Ok((items, brace.span.close().byte_range().start))
}

fn append(text: &str, items: &[Item], at: usize, input: &str) -> Result<String, String> {
    let mut names: BTreeSet<_> = items
        .iter()
        .filter_map(|item| match item {
            Item::Fn(f) => Some(f.sig.ident.unraw().to_string()),
            _ => None,
        })
        .collect();
    let additions = syn::parse_str::<syn::File>(input).map_err(|e| e.to_string())?;
    if additions.shebang.is_some() || !additions.attrs.is_empty() || additions.items.is_empty() {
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
    let (before, after) = text
        .split_at_checked(at)
        .ok_or("invalid test module span")?;
    let indent = if after.is_empty() { "" } else { "    " };
    Ok(format!("{before}\n{indent}{}\n{after}", input.trim()))
}

fn overview(text: &str, items: &[Item], selected: Option<&ItemFn>) -> Result<String, String> {
    let mut out = String::new();
    for item in items {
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
    let file = syn::parse_str::<syn::File>(text).map_err(|e| e.to_string())?;
    let (items, at) = if path.ends_with("/tests.rs") {
        (file.items.as_slice(), text.len())
    } else if name.is_some() {
        return Err("inline test modules only support additions".into());
    } else {
        inline_tests(&file)?
    };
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
        return Ok(format!("{version}\n{}", overview(text, items, selected)?));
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
        append(text, items, at, super::edit::rust_source(input)?)?
    };
    syn::parse_str::<syn::File>(&updated).map_err(|e| e.to_string())?;
    disk::replace_source(root, path, text, &updated).map_err(|e| e.to_string())?;
    Ok(format!("updated {path}"))
}
