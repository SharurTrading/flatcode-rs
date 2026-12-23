//! Index public declarations and required tests in the embedded Rust fixtures once per build.
mod catalog_api;
mod catalog_snapshot;
mod private_indexes;

use proc_macro2::{TokenStream, TokenTree};
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs::File,
    io::{BufWriter, Write},
    path::PathBuf,
};
use syn::{Item, Visibility};

macro_rules! modules {
    ($($pin:literal => $file:literal { $($fields:tt)* })*) => {
        &[$(($pin, $file, include_str!($file))),*]
    };
}
macro_rules! folders {
    ($($folder:literal,)*) => {
        &[$(($folder, include!(concat!($folder, "/index.rs")))),*]
    };
}
fn declaration(item: &Item) -> Option<String> {
    let (visibility, name) = match item {
        Item::Fn(value) => (&value.vis, &value.sig.ident),
        Item::Struct(value) => (&value.vis, &value.ident),
        Item::Enum(value) => (&value.vis, &value.ident),
        Item::Type(value) => (&value.vis, &value.ident),
        Item::Trait(value) => (&value.vis, &value.ident),
        _ => return None,
    };
    matches!(visibility, Visibility::Public(_)).then(|| name.to_string())
}

// Only a module's opening example is guidance. Item docs can describe unrelated APIs.
fn caller_example(source: &str) -> Result<Option<(usize, String)>, &'static str> {
    let mut docs = source.lines().map_while(|line| line.strip_prefix("//!"));
    let Some(start) = docs.position(|line| line.trim() == "```rust") else {
        return Ok(None);
    };
    let mut lines = Vec::new();
    for line in docs {
        if line.trim() == "```" {
            if lines.is_empty() {
                return Err("empty caller example");
            }
            return Ok(Some((start.saturating_add(1), lines.join("\n"))));
        }
        if line.trim_start().starts_with('#') {
            return Err("caller examples must show all setup");
        }
        lines.push(line.strip_prefix(' ').unwrap_or(line));
    }
    Err("unclosed caller example")
}

fn required_cases(items: &[Item], path: &str, cases: &mut Vec<String>) -> Result<(), String> {
    for item in items {
        if let Item::Mod(module) = item
            && let Some((_, children)) = &module.content
        {
            required_cases(children, &format!("{path}{}::", module.ident), cases)?;
        }
        let Item::Fn(function) = item else {
            continue;
        };
        if !function.attrs.iter().any(|attr| {
            attr.path()
                .segments
                .last()
                .is_some_and(|s| s.ident == "test")
        }) {
            continue;
        }
        let name = function.sig.ident.to_string();
        if path != "tests::" {
            return Err(format!("put {path}{name} directly in mod tests"));
        }
        if function
            .attrs
            .iter()
            .any(|attr| attr.path().is_ident("ignore"))
        {
            return Err(format!("required test {name} cannot be ignored"));
        }
        let words = name.split('_').filter(|word| {
            !matches!(*word, "test" | "case" | "contract") && word.chars().any(char::is_alphabetic)
        });
        if words.count() < 2 {
            return Err(format!(
                "name the behavior tested by {name}, e.g. rejects_zero_capacity"
            ));
        }
        if cases.contains(&name) {
            return Err(format!("duplicate required test {name}"));
        }
        cases.push(name);
    }
    Ok(())
}

// Byte offsets preserve comments and string literals. Macro arguments can also
// refer to siblings, so collect paths from the tokens before expanding macros.
fn crate_paths(tokens: TokenStream, offsets: &mut Vec<usize>) {
    let mut tokens = tokens.into_iter().peekable();
    while let Some(token) = tokens.next() {
        match token {
            TokenTree::Group(group) => crate_paths(group.stream(), offsets),
            TokenTree::Ident(name)
                if name == "crate"
                    && matches!(tokens.peek(), Some(TokenTree::Punct(p)) if p.as_char() == ':') =>
            {
                offsets.push(name.span().byte_range().start);
            }
            _ => {}
        }
    }
}

fn import_paths(tokens: TokenStream, items: &[Item]) -> Vec<(usize, bool)> {
    let mut offsets = Vec::new();
    crate_paths(tokens, &mut offsets);
    let mut paths = Vec::new();
    for start in offsets {
        let in_tests = items.iter().any(|item| {
            matches!(item, Item::Mod(m)
                if m.ident == "tests" && m.content.as_ref().is_some_and(|(braces,_)|
                    braces.span.join().byte_range().contains(&start)))
        });
        paths.push((start, in_tests));
    }
    paths
}

fn main() -> Result<(), Box<dyn Error>> {
    type Group = (
        &'static str,
        &'static [(&'static str, &'static str, &'static str)],
    );
    const SOURCES: &[Group] = include!("../catalog/rust/index.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing Cargo output directory")?);
    catalog_snapshot::record_scope(&out)?;
    let mut private = BufWriter::new(File::create(out.join("private_indexes.rs"))?);
    writeln!(private, "&[")?;
    let mut entries = BTreeMap::new();
    for &(folder, group) in SOURCES {
        for &(pin, filename, source) in group {
            let suite = catalog_snapshot::suite(folder, filename);
            let tokens = source
                .parse::<TokenStream>()
                .map_err(|error| format!("{pin}: {error}"))?;
            let file: syn::File =
                syn::parse2(tokens.clone()).map_err(|error| format!("{pin}: {error}"))?;
            let public_api = catalog_api::summarize(source, tokens.clone(), &file.items)
                .map_err(|error| format!("{pin}: {error}"))?;
            let paths = import_paths(tokens, &file.items);
            if let Some(private_indexes::Projection {
                source: projected,
                caller,
            }) = private_indexes::project(pin, source, &file.items)?
            {
                let tokens = projected.parse::<TokenStream>()?;
                let syntax = syn::parse2::<syn::File>(tokens.clone())?;
                let api = catalog_api::summarize(&projected, tokens.clone(), &syntax.items)?;
                let imports = import_paths(tokens, &syntax.items);
                writeln!(
                    private,
                    "PrivateIndex {{ pin: {pin:?}, source: {projected:?}, paths: &{imports:?}, api: {:?}, caller: {caller:?} }},",
                    api.text
                )?;
            }
            let names: Vec<_> = file.items.iter().filter_map(declaration).collect();
            let mut tests = Vec::new();
            required_cases(&file.items, "", &mut tests)
                .map_err(|error| format!("{pin}: {error}"))?;
            if tests.is_empty() {
                return Err(format!("{pin} has no required tests").into());
            }
            let example = caller_example(source).map_err(|error| format!("{pin}: {error}"))?;
            if entries
                .insert(pin, (names, tests, example, paths, public_api, suite))
                .is_some()
            {
                return Err(format!("duplicate catalog pin {pin}").into());
            }
        }
    }
    writeln!(private, "]")?;
    private.flush()?;
    let mut index = BufWriter::new(File::create(out.join("catalog_index.rs"))?);
    let mut imports = BufWriter::new(File::create(out.join("catalog_paths.rs"))?);
    let mut api = BufWriter::new(File::create(out.join("catalog_api.rs"))?);
    writeln!(imports, "&[")?;
    writeln!(index, "&[")?;
    writeln!(api, "&[")?;
    for (pin, (names, tests, example, paths, public_api, suite)) in entries {
        if !paths.is_empty() {
            writeln!(imports, "({pin:?}, &{paths:?}),")?;
        }
        writeln!(
            index,
            "SourceInfo {{suite: {suite:?}, pin: {pin:?}, declarations: &{names:?}, tests: &{tests:?}, caller_example: {example:?}}},"
        )?;
        writeln!(
            api,
            "PublicApi {{ pin: {pin:?}, text: {:?}, types: &{:?} }},",
            public_api.text, public_api.types
        )?;
    }
    writeln!(index, "]")?;
    index.flush()?;
    writeln!(imports, "]")?;
    imports.flush()?;
    writeln!(api, "]")?;
    api.flush()?;
    Ok(())
}
