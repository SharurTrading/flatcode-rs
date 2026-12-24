//! Put handlers, helpers and imports where they belong in application files.
use super::render::{Files, Project};
use crate::{
    adapters::projects::{library::is_reserved, snapshot::invalid},
    domain::blueprint::Blueprint,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io,
    ops::Range,
    path::Path,
};
use syn::{Item, Visibility, spanned::Spanned as _};

/// Rust keywords make natural console commands, so only the generated identifier changes.
pub(super) fn handler(name: &str) -> String {
    if is_reserved(name) {
        format!("{name}_")
    } else {
        name.to_owned()
    }
}

/// The module holding a handler, its section when the architect named one.
pub(super) fn module(plan: &Blueprint, name: &str) -> String {
    plan.section(name)
        .map_or_else(|| handler(name), str::to_owned)
}

impl Project {
    /// Collect a handler for its module. Returns true the first time the module appears.
    pub(super) fn add_handler(&mut self, module: &str, handler: String, stub: String) -> bool {
        let path = format!("src/{module}.rs");
        self.handlers
            .entry(path.clone())
            .or_default()
            .push((handler, stub));
        self.exports.insert(path)
    }

    /// Write each module's starter in the order its section lists the commands.
    pub(super) fn seed_handlers(&mut self, plan: &Blueprint) {
        for (path, handlers) in &mut self.handlers {
            handlers.sort_by_key(|(name, _)| {
                plan.sections
                    .values()
                    .find_map(|listed| listed.iter().position(|command| handler(command) == *name))
            });
            let stubs: Vec<_> = handlers.iter().map(|(_, stub)| stub.as_str()).collect();
            self.seeds.insert(path.clone(), stubs.join("\n").into());
        }
    }
}

fn parse(text: &str) -> Result<syn::File, String> {
    syn::parse_file(text).map_err(|e| e.to_string())
}

fn name(item: &Item) -> Option<String> {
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

fn function<'a>(file: &'a syn::File, name: &str) -> Option<&'a syn::ItemFn> {
    file.items.iter().find_map(|item| match item {
        Item::Fn(item) if item.sig.ident == name => Some(item),
        _ => None,
    })
}

fn defines(text: &str, name: &str) -> Result<bool, String> {
    Ok(function(&parse(text)?, name).is_some())
}

fn words(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn imports(file: &syn::File) -> impl DoubleEndedIterator<Item = Range<usize>> {
    file.items
        .iter()
        .filter(|item| matches!(item, Item::Use(_)))
        .map(|item| item.span().byte_range())
}

/// Add `extra` to `base`, keeping imports together and refusing to define a name twice.
fn combine(base: &str, extra: &str) -> Result<String, String> {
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
    let present: BTreeSet<_> = imports(&current)
        .filter_map(|range| base.get(range))
        .map(words)
        .collect();
    let mut body = extra.to_owned();
    let mut missing = Vec::new();
    for range in imports(&added).rev() {
        let line = extra.get(range.clone()).ok_or("invalid import span")?;
        if !present.contains(&words(line)) {
            missing.insert(0, line);
        }
        body.replace_range(range, "");
    }
    let mut text = base.to_owned();
    if !missing.is_empty() {
        let header = current.attrs.iter().map(|item| item.span().byte_range());
        let lines = missing.join("\n");
        match header.chain(imports(&current)).last() {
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

#[derive(Default)]
pub(super) struct Placed {
    pub files: Files,
    pub retired: BTreeSet<String>,
}

/// Add missing handlers to section files and move in any that had a file of their own.
pub(super) fn place(
    root: &Path,
    project: &Project,
    historical: &BTreeSet<&str>,
) -> io::Result<Placed> {
    let mut sources = BTreeMap::new();
    for path in historical.iter().filter(|path| is_module_file(path)) {
        if let Some(bytes) = super::sync::project_bytes(root, path)? {
            let text = String::from_utf8(bytes).map_err(|_| invalid("expected UTF-8 source"))?;
            sources.insert(*path, text);
        }
    }
    let located = |path: &str, e: String| invalid(format!("{path}: {e}"));
    let mut placed = Placed::default();
    for (path, handlers) in &project.handlers {
        let known = historical.contains(path.as_str());
        let current = sources.get(path.as_str());
        if known && (current.is_none() || !path_is_section(path, handlers)) {
            continue;
        }
        let mut text = current.cloned().unwrap_or_default();
        for (handler, stub) in handlers {
            if defines(&text, handler).map_err(|e| located(path, e))? {
                continue;
            }
            let single = format!("src/{handler}.rs");
            let mut source = stub.as_str();
            for (other, code) in sources.iter().filter(|(other, _)| **other != path.as_str()) {
                let held = match holds_handler(code, handler) {
                    Err(e) if *other == single => return Err(located(other, e)),
                    result => result.unwrap_or(false),
                };
                if !held {
                    continue;
                }
                if *other != single || project.seeds.contains_key(&single) {
                    return Err(invalid(format!(
                        "{handler} is already in {other}. Keep it in that section"
                    )));
                }
                source = code;
                placed.retired.insert(single.clone());
            }
            text = combine(&text, source).map_err(|e| located(&single, e))?;
        }
        if current != Some(&text) {
            placed.files.insert(path.clone(), text.into_bytes());
        }
    }
    Ok(placed)
}

fn is_module_file(path: &str) -> bool {
    path != "src/main.rs" && Path::new(path).parent() == Some(Path::new("src"))
}

/// Handlers take `state` first, which separates them from other functions with the same name.
fn holds_handler(text: &str, name: &str) -> Result<bool, String> {
    let file = parse(text)?;
    let first = function(&file, name).and_then(|item| item.sig.inputs.first());
    Ok(matches!(first, Some(syn::FnArg::Typed(input))
        if matches!(&*input.pat, syn::Pat::Ident(name) if name.ident == "state")))
}

/// Leave a finished single-command file alone, since it may re-export its handler.
fn path_is_section(path: &str, handlers: &[(String, String)]) -> bool {
    !matches!(handlers, [(name, _)] if path == format!("src/{name}.rs"))
}
