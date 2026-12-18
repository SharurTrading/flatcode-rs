//! Disposable local catalog, deterministic discovery and compatibility previews.

mod index;
mod library;
mod model;
mod pilot;
mod recipe;
mod search;

pub use index::{Catalog, CatalogError, ReindexReport};
pub(crate) use library::Item;
pub use model::{
    Attribute, Availability, Blocking, Child, Completion, Constraint, Package, PackageKind,
    PackagePin, Requirement, Slot, SlotKind, Variant,
};
pub(crate) use recipe::{Parameter, ParameterKind, Recipe, SlotChoice};
pub use search::{ChildPreview, Compatibility, Finding, SearchReport, SearchRequest, SearchResult};

#[cfg(test)]
mod tests;
