//! Select an immutable project recipe and verify a fresh build before installation.

mod brief;
mod library;
mod parameters;
mod project;

pub use brief::brief;
pub use library::{Library, verify_module};
pub use parameters::Application;
pub(crate) use parameters::Value;
pub(crate) use project::Resolution;
pub use project::{Build, ProjectStore, ProjectTools, SelectionError, assemble, replay};
