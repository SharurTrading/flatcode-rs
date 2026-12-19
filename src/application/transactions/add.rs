use super::{Build, Library, ProjectStore, ProjectTools};
use crate::application::catalog::Item;

/// Extend only the explicit selections. The catalog resolves their shared dependencies.
pub(crate) fn add(projects: &impl ProjectTools, item: &'static Item) -> Result<(), String> {
    let existing = projects.attached().map_err(|e| e.to_string())?;
    let mut retained = Vec::new();
    let previous = match existing.as_ref() {
        Some(build @ Build::Library(library)) => {
            let mut stage = projects.stage(build).map_err(|e| e.to_string())?;
            stage.validate().map_err(|e| e.to_string())?;
            if library.roots().any(|root| root == item) {
                return projects.reuse_attached(&stage).map_err(|e| e.to_string());
            }
            retained.extend(library.roots());
            Some(stage)
        }
        Some(_) => return Err("expected an attached module library".into()),
        None => None,
    };
    let library = Library::from_items(item, retained).map_err(|e| e.to_string())?;
    let mut stage = projects
        .stage(&Build::Library(library))
        .map_err(|e| e.to_string())?;
    stage.validate().map_err(|e| e.to_string())?;
    projects
        .attach(stage, previous.as_ref())
        .map_err(|e| e.to_string())
}
