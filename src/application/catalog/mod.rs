//! Disposable local catalog, deterministic discovery and compatibility previews.

mod capabilities;
mod index;
mod keywords;
mod library;
mod lookup;
mod model;
mod pilot;
mod recipe;
mod search;

pub use index::{Catalog, CatalogError, ReindexReport};
pub(crate) use library::{Item, items};
pub use model::{
    Attribute, Availability, Blocking, Boundary, Child, Completion, Constraint, Overflow, Package,
    PackageKind, PackagePin, Requirement, Slot, SlotKind, Variant,
};
pub(crate) use recipe::{Parameter, ParameterKind, Recipe, SlotChoice};
pub use search::{ChildPreview, Compatibility, Finding, SearchReport, SearchRequest, SearchResult};

#[cfg(test)]
mod tests;
