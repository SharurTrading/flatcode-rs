//! Resolve explicitly chosen patterns and their dependencies in one transaction.

use super::{catalog::Item, transactions::Library};
use crate::domain::blueprint::{Blueprint, Pattern};
use std::collections::BTreeMap;

/// A validated design with exactly the module graph selected by its bindings.
///
/// Only the application resolver can construct this pair.
///
/// ```compile_fail,E0451
/// use flatcode::application::{blueprint::ResolvedBlueprint, transactions::Library};
/// use flatcode::domain::blueprint::Blueprint;
/// fn substitute(design: Blueprint, library: Library) -> ResolvedBlueprint {
///     ResolvedBlueprint { design, library }
/// }
/// ```
pub struct ResolvedBlueprint {
    design: Blueprint,
    library: Library,
}

impl ResolvedBlueprint {
    /// Bound services, records, workflows and factories.
    #[must_use]
    pub fn design(&self) -> &Blueprint {
        &self.design
    }

    /// The selected roots and their complete set of dependencies.
    #[must_use]
    pub fn library(&self) -> &Library {
        &self.library
    }
}

/// Materialize a complete design using the target language and filesystem.
pub trait BlueprintStore {
    /// Check the staged design before updating any files in the destination.
    ///
    /// # Errors
    /// Reject incompatible names, validation failures or local conflicts.
    fn deliver(
        &self,
        resolved: &ResolvedBlueprint,
        destination: &str,
        preview: bool,
    ) -> Result<String, String>;
}

/// Resolve the whole module graph once. No search or fallback selection is allowed.
///
/// # Errors
/// Reports invalid bindings, absent modules, failed checks and write conflicts.
pub fn generate(
    mut design: Blueprint,
    destination: &str,
    preview: bool,
    store: &impl BlueprintStore,
) -> Result<String, String> {
    design.bind()?;
    let mut roots = BTreeMap::new();
    let services = design
        .services
        .values()
        .map(|service| match service.pattern {
            Pattern::Latest => "data.latest_by_key",
            Pattern::Consensus => "data.latest_consensus",
            Pattern::Schedule => "data.partial_plan",
            Pattern::Search => "search.snapshot_index",
        });
    let factories = design.factories.values().map(|_| "backend.bounded_queue");
    for id in services
        .chain(factories)
        .chain(design.components.iter().map(String::as_str))
    {
        let item =
            Item::lookup(id).ok_or_else(|| format!("unknown or ambiguous component {id}"))?;
        roots.insert(item.pin, item);
    }
    let mut roots = roots.into_values();
    let primary = roots.next().ok_or("no patterns selected")?;
    let library = Library::from_items(primary, roots.collect()).map_err(|e| e.to_string())?;
    store.deliver(&ResolvedBlueprint { design, library }, destination, preview)
}
