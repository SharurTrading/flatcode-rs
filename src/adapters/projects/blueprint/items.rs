//! Read and combine the items of an application source file.
use std::{collections::BTreeSet, ops::Range};
use syn::{Item, UseTree, Visibility, spanned::Spanned as _};

pub(super) fn parse(text: &str) -> Result<syn::File, String> {
    syn::parse_file(text).map_err(|e| e.to_string())
}

pub(super) fn name(item: &Item) -> Option<String> {
    Some(match item {
        Item::Const(item) => item.ident.to_string(),
        Item::Enum(item) => item.ident.to_string(),
        Item::Fn(item) => item.sig.ident.to_string(),
        Item::Mod(item) => item.ident.to_string(),
        Item::Static(item) => item.ident.to_string(),
        Item::Struct(item) => item.ident.to_string(),
        Item::Trait(item) => item.ident.to_string(),
        Item::Type(item) => item.ident.to_string(),
        _ => return None,
    })
}

pub(super) fn function<'a>(file: &'a syn::File, name: &str) -> Option<&'a syn::ItemFn> {
    file.items.iter().find_map(|item| match item {
        Item::Fn(item) if item.sig.ident == name => Some(item),
        _ => None,
    })
}

pub(super) fn defines(text: &str, name: &str) -> Result<bool, String> {
    Ok(function(&parse(text)?, name).is_some())
}

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// One name brought into scope, such as `Parcel` from `crate::domain::Parcel`.
pub(super) struct Import {
    pub name: String,
    pub path: String,
}

fn leaves(tree: &UseTree, prefix: &str, found: &mut Vec<Import>) {
    let mut add = |name: String, path: String| found.push(Import { name, path });
    match tree {
        UseTree::Path(path) => leaves(&path.tree, &format!("{prefix}{}::", path.ident), found),
        UseTree::Name(item) => add(item.ident.to_string(), format!("{prefix}{}", item.ident)),
        UseTree::Rename(item) => add(
            item.rename.to_string(),
            format!("{prefix}{} as {}", item.ident, item.rename),
        ),
        UseTree::Glob(_) => add("*".into(), format!("{prefix}*")),
        UseTree::Group(group) => {
            for tree in &group.items {
                leaves(tree, prefix, found);
            }
        }
    }
}

/// Private imports without attributes can move with the code that uses them.
pub(super) fn imported(item: &Item) -> Option<Vec<Import>> {
    let Item::Use(item) = item else { return None };
    if !matches!(item.vis, Visibility::Inherited) || !item.attrs.is_empty() {
        return None;
    }
    let mut found = Vec::new();
    let root = if item.leading_colon.is_some() {
        "::"
    } else {
        ""
    };
    leaves(&item.tree, root, &mut found);
    Some(found)
}

fn uses(file: &syn::File) -> impl DoubleEndedIterator<Item = (&Item, Range<usize>)> {
    file.items
        .iter()
        .filter(|item| matches!(item, Item::Use(_)))
        .map(|item| (item, item.span().byte_range()))
}

/// Add `extra` to `base`, keeping imports together and refusing to define a name twice.
pub(super) fn combine(base: &str, extra: &str) -> Result<String, String> {
    let (current, added) = (parse(base)?, parse(extra)?);
    if !added.attrs.is_empty() {
        return Err("remove file-level attributes and docs before moving code".into());
    }
    let taken: BTreeSet<_> = current.items.iter().filter_map(name).collect();
    if let Some(repeated) = added
        .items
        .iter()
        .filter_map(name)
        .find(|name| taken.contains(name))
    {
        return Err(format!("{repeated} is already defined in this file"));
    }
    let present: BTreeSet<_> = uses(&current)
        .filter_map(|(item, _)| imported(item))
        .flatten()
        .map(|import| import.path)
        .collect();
    let mut body = extra.to_owned();
    let mut missing = Vec::new();
    for (item, range) in uses(&added).rev() {
        let line = extra.get(range.clone()).ok_or("invalid import span")?;
        let imports = imported(item).unwrap_or_default();
        if imports.iter().any(|import| present.contains(&import.path)) {
            for import in imports.iter().filter(|i| !present.contains(&i.path)) {
                missing.insert(0, format!("use {};", import.path));
            }
        } else {
            missing.insert(0, line.to_owned());
        }
        body.replace_range(range, "");
    }
    let mut text = base.to_owned();
    if !missing.is_empty() {
        let header = current.attrs.iter().map(|item| item.span().byte_range());
        let lines = missing.join("\n");
        match header.chain(uses(&current).map(|(_, range)| range)).last() {
            Some(range) => text.insert_str(range.end, &format!("\n{lines}")),
            None => text.insert_str(0, &format!("{lines}\n\n")),
        }
    }
    let text = format!("{}\n\n{}", text.trim(), body.trim());
    let text = format!("{}\n", text.trim());
    parse(&text)?;
    Ok(text)
}

/// Split an edit into the selected function and the private code it brings with it.
pub(super) fn split<'a>(input: &'a str, target: &str) -> Result<(&'a str, String), String> {
    let Ok(file) = parse(input) else {
        return Ok((input, String::new()));
    };
    let Some(selected) = function(&file, target).filter(|_| file.items.len() > 1) else {
        return Ok((input, String::new()));
    };
    for item in &file.items {
        let private = match item {
            Item::Use(item) => matches!(item.vis, Visibility::Inherited),
            Item::Const(item) => matches!(item.vis, Visibility::Inherited),
            Item::Fn(item) => item.sig.ident == target || matches!(item.vis, Visibility::Inherited),
            _ => false,
        };
        if !private {
            return Err("only add an import, constant or private helper with the function".into());
        }
    }
    let range = selected.span().byte_range();
    let mut rest = input.to_owned();
    rest.replace_range(range.clone(), "");
    Ok((input.get(range).ok_or("invalid function span")?, rest))
}

pub(super) fn extend(text: &str, extra: &str) -> Result<String, String> {
    if extra.trim().is_empty() {
        return Ok(text.to_owned());
    }
    combine(text, extra)
}

/// List the private helpers beside a function so the next edit can reuse them.
pub(super) fn helpers(text: &str, except: &str) -> Result<String, String> {
    let mut listing = String::new();
    for item in parse(text)?.items {
        if let Item::Fn(item) = item
            && matches!(item.vis, Visibility::Inherited)
            && item.sig.ident != except
        {
            let span = item.sig.span().byte_range();
            let signature = text.get(span).ok_or("invalid signature span")?;
            listing.push_str("\n// In this file: ");
            listing.push_str(&words(signature));
        }
    }
    Ok(listing)
}
