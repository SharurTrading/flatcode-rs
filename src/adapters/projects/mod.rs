//! Reproducible local projects assembled from embedded, versioned inputs.

mod files;
mod snapshot;

pub use snapshot::{LocalProjects, StagedProject};
