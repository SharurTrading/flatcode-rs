use std::collections::BTreeSet;

use super::{Build, Library, ProjectStore, ProjectTools};
use crate::application::catalog::Item;

/// Extend only the explicit selections. The catalog resolves their shared dependencies.
pub(crate) fn add(
    projects: &impl ProjectTools,
    items: &[&'static Item],
) -> Result<Vec<&'static Item>, String> {
    let selected = {
        let mut pins = BTreeSet::new();
        items
            .iter()
            .copied()
            .filter(|item| pins.insert(item.pin))
            .collect::<Vec<_>>()
    };
    if selected.is_empty() {
        return Err("expected at least one module".into());
    }
    let existing = projects.attached().map_err(|e| e.to_string())?;
    let (previous, retained) = match existing.as_ref() {
        Some(build @ Build::Library(library)) => {
            let mut stage = projects.stage(build).map_err(|e| e.to_string())?;
            stage.validate().map_err(|e| e.to_string())?;
            (Some(stage), library.roots().collect::<Vec<_>>())
        }
        Some(_) => return Err("expected an attached module library".into()),
        None => (None, Vec::new()),
    };
    let mut additions = selected
        .iter()
        .copied()
        .filter(|item| !retained.iter().any(|root| root.pin == item.pin));
    let Some(primary) = additions.next() else {
        let stage = previous.as_ref().ok_or("expected at least one module")?;
        projects.reuse_attached(stage).map_err(|e| e.to_string())?;
        return Ok(selected);
    };
    let library = Library::from_items(primary, additions.chain(retained.iter().copied()).collect())
        .map_err(|e| e.to_string())?;
    let mut stage = projects
        .stage(&Build::Library(library))
        .map_err(|e| e.to_string())?;
    stage.validate().map_err(|e| e.to_string())?;
    projects
        .attach(stage, previous.as_ref())
        .map_err(|e| e.to_string())?;
    Ok(selected)
}
