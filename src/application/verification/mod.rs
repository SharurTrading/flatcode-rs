//! Advisory impact analysis for the embedded catalog.

mod execution;
mod inventory;
mod plan;
#[cfg(test)]
mod tests;

pub use execution::{CheckMode, CheckSession, Execution};
pub(crate) use execution::{check_results, execute};
pub(crate) use inventory::{Batch, Plan, Reason};
pub use inventory::{Checks, Snapshot};
pub(crate) use plan::plan;
