//! Advisory impact analysis for the embedded catalog.

mod inventory;
mod plan;
#[cfg(test)]
mod tests;

pub(crate) use inventory::{Batch, Plan, Reason};
pub use inventory::{Checks, Snapshot};
pub(crate) use plan::plan;
