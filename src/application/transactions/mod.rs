//! Select an immutable project recipe and verify a fresh build before installation.

mod add;
mod brief;
mod library;
mod parameters;
mod project;
mod stage;

pub(crate) use add::add;
pub use brief::brief;
pub use library::{Library, verify_module};
pub use parameters::Application;
pub(crate) use parameters::Value;
pub(crate) use project::Resolution;
pub use project::{
    Build, Export, ExportKind, ProjectStore, ProjectTools, SelectionError, assemble, replay,
};

pub(crate) use stage::Stage;
pub use stage::{StageFile, StageReceipt};
