//! Flatcode is an architecture-first, verification-driven software synthesis
//! engine intended for small local coding models.
//!
//! The pilot discovers local components and builds reproducible Rust examples.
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

// Use the same graph operations for internal validation and exported rebuild plans.
#[path = "../catalog/rust/data/graphs/dependencies/affected_consumers.rs"]
mod affected_consumers;
#[path = "../catalog/rust/data/graphs/planning/dependency_layers.rs"]
mod dependency_layers;
#[path = "../catalog/rust/data/graphs/dependencies/missing_dependencies.rs"]
mod missing_dependencies;
#[path = "../catalog/rust/data/graphs/traversal/reachable_nodes.rs"]
mod reachable_nodes;
#[path = "../catalog/rust/data/graphs/planning/rebuild_plan.rs"]
mod rebuild_plan;
#[path = "../catalog/rust/data/graphs/dependencies/reverse_dependencies.rs"]
mod reverse_dependencies;
