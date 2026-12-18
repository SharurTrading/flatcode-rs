//! Flatcode is an architecture-first, verification-driven software synthesis
//! engine intended for small local coding models.
//!
//! The pilot connects a pinned local fixture to the typed inspection, preview
//! and verification paths. It does not publish packages or certify projects.

pub mod adapters;
pub mod application;
pub mod domain;
pub mod interfaces;

/// The version reported by this build.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
