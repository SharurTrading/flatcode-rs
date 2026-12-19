//! Reproducible local projects assembled from embedded, versioned inputs.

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
mod proofs;
mod snapshot;
mod toolchain;

pub use snapshot::{LocalProjects, StagedProject};
