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
    library: Option<Library>,
}

impl ResolvedBlueprint {
    /// Bound services, records, workflows and factories.
    #[must_use]
    pub fn design(&self) -> &Blueprint {
        &self.design
    }

    /// Explicitly selected components. A plain library may choose none.
    pub(crate) fn roots(&self) -> impl Iterator<Item = &'static Item> + '_ {
        self.library.iter().flat_map(Library::roots)
    }

    /// Every component the application receives, including dependencies.
    pub fn pins(&self) -> impl Iterator<Item = &'static str> + '_ {
        self.library.iter().flat_map(Library::pins)
    }
}

/// How to deliver the selected blueprint.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery<'a> {
    /// List business assignments or describe one, without delivering a project.
    Task(Option<&'a str>),
    /// List generated bindings or describe one without running project code.
    Show(Option<&'a str>),
    /// Execute the application checks from an independent architect's plan.
    Verify(&'a str),
    /// Report the proposed edits without executing generated code.
    Preview,
    /// Execute the whole scaffold validation suite.
    Fresh,
    /// Allow previously completed checks for identical local inputs.
    Reuse,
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
        delivery: Delivery<'_>,
    ) -> Result<String, String>;
}

pub(crate) fn pattern_id(pattern: Pattern) -> &'static str {
    match pattern {
        Pattern::History | Pattern::Changes => "data.group_by_key",
        Pattern::Lookup | Pattern::Latest => "data.latest_by_key",
        Pattern::Consensus => "data.latest_consensus",
        Pattern::Schedule => "data.partial_plan",
        Pattern::Search => "search.snapshot_index",
    }
}

pub(crate) const QUEUE: &str = "backend.bounded_queue";

pub(crate) fn depends_on_change(root: &str, changed: impl Fn(&str) -> bool) -> bool {
    let mut pending = vec![root];
    let mut seen = std::collections::BTreeSet::new();
    while let Some(id) = pending.pop() {
        let Some(item) = Item::lookup(id) else {
            return true;
        };
        if seen.insert(item.pin) {
            if changed(item.pin) {
                return true;
            }
            pending.extend(item.requires().iter().copied());
        }
    }
    false
}

/// Resolve the whole module graph once. No search or fallback selection is allowed.
///
/// # Errors
/// Reports invalid bindings, absent modules, failed checks and write conflicts.
pub fn generate(
    mut design: Blueprint,
    destination: &str,
    delivery: Delivery<'_>,
    store: &impl BlueprintStore,
) -> Result<String, String> {
    design.bind()?;
    let mut roots = BTreeMap::new();
    let services = design
        .services
        .values()
        .map(|service| pattern_id(service.pattern));
    let factories = design.factories.values().map(|_| QUEUE);
    for id in services
        .chain(factories)
        .chain((!design.tables.is_empty()).then_some("storage.sparse_transaction@0.1.0"))
        .chain(design.components.iter().map(String::as_str))
    {
        let item =
            Item::lookup(id).ok_or_else(|| format!("unknown or ambiguous component {id}"))?;
        roots.insert(item.pin, item);
    }
    let mut roots = roots.into_values();
    let library = roots
        .next()
        .map(|primary| Library::from_items(primary, roots.collect()))
        .transpose()
        .map_err(|e| e.to_string())?;
    store.deliver(
        &ResolvedBlueprint { design, library },
        destination,
        delivery,
    )
}
