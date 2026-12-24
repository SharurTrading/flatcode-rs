//! Flatcode is an architecture-first, verification-driven software synthesis
//! engine intended for small local coding models.
//!
//! The Rust pilot compiles a blueprint into a project with checked components.
//! It does not publish packages or certify projects.

pub mod adapters;
pub mod application;
pub mod domain;
pub mod interfaces;

/// The version reported by this build.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

// Flatcode uses its own catalog components, so exported projects get the same code.
#[path = "../catalog/rust/data/graphs/dependencies/affected_consumers.rs"]
mod affected_consumers;
#[path = "../catalog/rust/data/graphs/planning/dependency_layers.rs"]
mod dependency_layers;
#[path = "../catalog/rust/storage/paths/lexical/folder_children.rs"]
mod folder_children;
#[path = "../catalog/rust/data/graphs/dependencies/missing_dependencies.rs"]
mod missing_dependencies;
#[path = "../catalog/rust/data/graphs/traversal/reachable_nodes.rs"]
mod reachable_nodes;
#[path = "../catalog/rust/data/graphs/planning/rebuild_plan.rs"]
mod rebuild_plan;
#[path = "../catalog/rust/data/graphs/dependencies/reverse_dependencies.rs"]
mod reverse_dependencies;
