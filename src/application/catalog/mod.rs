//! Disposable local catalog, deterministic discovery and compatibility previews.

mod index;
mod model;
mod pilot;
mod search;

pub use index::{Catalog, CatalogError, ReindexReport};
pub use model::{
    Attribute, Availability, Blocking, Child, Completion, Constraint, Package, PackageKind,
    PackagePin, Requirement, Slot, SlotKind, Variant,
};
pub use search::{ChildPreview, Compatibility, Finding, SearchReport, SearchRequest, SearchResult};

#[cfg(test)]
mod tests;
