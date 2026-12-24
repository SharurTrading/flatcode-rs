//! Guard application edits with a fresh parse and the scaffold writer's lock.
use super::{index, placement, symbols, sync, test_edit};
use crate::{
    adapters::projects::LocalProjects,
    application::navigation::{ProjectEditor, ProjectIndex},
};
use std::path::Path;
use syn::spanned::Spanned as _;

impl ProjectEditor for LocalProjects {
    fn inspect_change(&self, name: &str, tests: &str) -> Result<String, String> {
        with_project(|root, project| {
            let code = edit_function(root, project, name, None)?;
            let outline =
                test_edit::edit(root, tests, project.application_source(tests)?, None, None)?;
            let (version, function) = code.split_once('\n').ok_or("missing function")?;
            let (test_version, helpers) = outline.split_once('\n').ok_or("missing test outline")?;
            let entry = project.editable(name)?;
            let references = &entry.symbol.ok_or("missing function")?.references;
            let mut context = format!("{version} {test_version}\n");
            for item in &entry.source.symbols {
                if item.signature.starts_with("const ") && references.contains_key(&item.qualified)
                {
                    context.push_str(
                        entry
                            .source
                            .text
                            .get(item.range.clone())
                            .ok_or("invalid constant span")?,
                    );
                    context.push('\n');
                }
            }
            Ok(format!("{context}{function}\nTests in {tests}:\n{helpers}"))
        })
    }

    fn edit_function(
        &self,
        name: &str,
        replacement: Option<(&str, &str)>,
    ) -> Result<String, String> {
        with_project(|root, project| edit_function(root, project, name, replacement))
    }

    fn edit_tests(
        &self,
        path: &str,
        name: Option<&str>,
        replacement: Option<(&str, &str)>,
    ) -> Result<String, String> {
        with_project(|root, project| {
            let text = project.application_source(path)?;
            test_edit::edit(root, path, text, name, replacement)
        })
    }
}

fn with_project(
    operation: impl FnOnce(&Path, &ProjectIndex) -> Result<String, String>,
) -> Result<String, String> {
    let root = std::env::current_dir().map_err(|e| e.to_string())?;
    let parent = root.parent().ok_or("missing project parent")?;
    let _lock = sync::lock(parent).map_err(|e| e.to_string())?;
    let project = index::read(&root)
        .map_err(|e| e.to_string())?
        .ok_or("run in a generated project")?;
    operation(&root, &project)
}

pub(super) fn rust_source(input: &str) -> Result<&str, String> {
    let text = input.trim();
    if !text.starts_with("```") {
        return Ok(text);
    }
    let (language, rest) = text.split_once('\n').ok_or("missing fenced Rust source")?;
    let (source, end) = rest.rsplit_once('\n').ok_or("missing closing fence")?;
    if !matches!(language.trim(), "```" | "```rs" | "```rust") || end != "```" {
        return Err("expected a single Rust code block".into());
    }
    Ok(source.trim())
}

fn header(source: &str, function: &syn::ItemFn) -> Result<String, String> {
    let prefix = source
        .get(function.span().byte_range().start..function.block.span().byte_range().start)
        .ok_or("invalid function span")?;
    prefix
        .parse::<proc_macro2::TokenStream>()
        .map(|tokens| tokens.to_string())
        .map_err(|e| e.to_string())
}

pub(super) fn checked_body<'a>(
    input: &'a str,
    source: &str,
    target: &syn::ItemFn,
) -> Result<(&'a str, syn::Block), String> {
    let input = rust_source(input)?;
    let body = if input.starts_with('{') {
        input
    } else {
        let proposed = syn::parse_str::<syn::ItemFn>(input)
            .map_err(|e| format!("expected a braced body or matching function: {e}"))?;
        if proposed.span().byte_range() != (0..input.len())
            || header(input, &proposed)? != header(source, target)?
        {
            return Err("keep the selected function's attributes and signature unchanged".into());
        }
        input
            .get(proposed.block.span().byte_range())
            .ok_or("invalid body span")?
    };
    let block = syn::parse_str::<syn::Block>(body).map_err(|e| e.to_string())?;
    if block.span().byte_range() != (0..body.len()) {
        return Err("only supply the braced body".into());
    }
    Ok((body, block))
}

fn edit_function(
    root: &Path,
    project: &ProjectIndex,
    name: &str,
    replacement: Option<(&str, &str)>,
) -> Result<String, String> {
    let entry = project.editable(name)?;
    let symbol = entry.symbol.ok_or("missing function")?;
    let text = &entry.source.text;
    // Cached navigation spans alone must never authorize a write.
    let parsed = symbols::parse(entry.path, text)?;
    if !parsed
        .iter()
        .any(|s| s.qualified == symbol.qualified && s.range == symbol.range && !s.test)
    {
        return Err("source index disagrees with current declaration".into());
    }
    let declaration = text
        .get(symbol.range.clone())
        .ok_or("invalid declaration span")?;
    let function = syn::parse_str::<syn::ItemFn>(declaration).map_err(|_| "select a function")?;
    let version =
        sync::digest(format!("{}\0{}\0{text}", entry.location(), symbol.qualified).as_bytes());
    let Some((expected, body)) = replacement else {
        let helpers = placement::helpers(text, &function.sig.ident.to_string())?;
        return Ok(format!("{version}\n{declaration}{helpers}"));
    };
    if expected != version {
        return Err("stale edit, inspect the function again".into());
    }
    let (body, extra) = placement::split(rust_source(body)?, &function.sig.ident.to_string())?;
    let (body, _) = checked_body(body, declaration, &function)?;
    let mut changed = declaration.to_owned();
    changed.replace_range(function.block.span().byte_range(), body);
    let mut updated = text.clone();
    updated.replace_range(symbol.range.clone(), &changed);
    let updated = placement::extend(&updated, &extra)?;
    syn::parse_file(&updated).map_err(|e| e.to_string())?;
    sync::replace_source(root, entry.path, text, &updated).map_err(|e| e.to_string())?;
    Ok(format!("updated {}", entry.location()))
}
