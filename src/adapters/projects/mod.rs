//! Reproducible local projects assembled from embedded, versioned inputs.

mod blueprint;
mod cache;
mod checks;
mod examples;
mod export;
mod files;
mod fixes;
mod impact;
mod impact_run;
mod jobs;
mod library;
mod link;
mod profile;
mod proofs;
mod registry;
mod snapshot;
mod stage;
mod toolchain;

pub use snapshot::{LocalProjects, StagedProject};
