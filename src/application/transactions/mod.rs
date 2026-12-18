//! Select an immutable project recipe and verify a fresh build before installation.

mod brief;
mod library;
mod project;

pub use brief::brief;
pub use library::Library;
pub(crate) use project::Resolution;
pub use project::{Build, JobApp, ProjectStore, ProjectTools, SelectionError, assemble, replay};
