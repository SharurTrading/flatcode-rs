//! Flatcode is an architecture-first, verification-driven software synthesis
//! engine intended for small local coding models.
//!
//! The pilot discovers local components and builds reproducible Rust examples.
//! It does not publish packages or certify projects.

pub mod adapters;
pub mod application;
pub mod domain;
pub mod interfaces;

/// The version reported by this build.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
