//! Discover components, bind a project and coordinate local validation.

pub mod blueprint;
pub mod catalog;
pub(crate) mod context;
pub mod navigation;
mod pages;
pub mod receipts;
pub mod transactions;
pub mod verification;

pub use pages::{Bindings, PageTools, Pages, PilotError};
