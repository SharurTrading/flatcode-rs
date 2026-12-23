//! Edit one application function using a fresh parse and the scaffold writer's lock.
use super::{index, symbols, sync};
use crate::{adapters::projects::LocalProjects, application::navigation::ProjectEditor};
use syn::spanned::Spanned as _;

impl ProjectEditor for LocalProjects {
    fn edit_function(
        &self,
        name: &str,
        replacement: Option<(&str, &str)>,
    ) -> Result<String, String> {
        let root = std::env::current_dir().map_err(|e| e.to_string())?;
        let parent = root.parent().ok_or("missing project parent")?;
        let _lock = sync::lock(parent).map_err(|e| e.to_string())?;
        let project = index::read(&root)
            .map_err(|e| e.to_string())?
            .ok_or("run in a generated project")?;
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
        let function =
            syn::parse_str::<syn::ItemFn>(declaration).map_err(|_| "select a function")?;
        let version =
            sync::digest(format!("{}\0{}\0{text}", entry.location(), symbol.qualified).as_bytes());
        let Some((expected, body)) = replacement else {
            return Ok(format!("{version}\n{declaration}"));
        };
        if expected != version {
            return Err("stale edit, inspect the function again".into());
        }
        let body = body.trim();
        let block = syn::parse_str::<syn::Block>(body)
            .map_err(|e| format!("expected a braced function body: {e}"))?;
        if block.span().byte_range() != (0..body.len()) {
            return Err("only supply the braced body".into());
        }
        let mut changed = declaration.to_owned();
        changed.replace_range(function.block.span().byte_range(), body);
        let mut updated = text.clone();
        updated.replace_range(symbol.range.clone(), &changed);
        syn::parse_file(&updated).map_err(|e| e.to_string())?;
        sync::replace_source(&root, entry.path, text, &updated).map_err(|e| e.to_string())?;
        Ok(format!("updated {}", entry.location()))
    }
}
