//! Flatcode is an architecture-first, verification-driven software synthesis
//! engine intended for small local coding models.
//!
//! The crate is organised into four layers: `domain`, `application`, `adapters`
//! and `interfaces`. Only the inbound interface layer is wired so far; the
//! remaining directories are reserved module boundaries described by their
//! READMEs. See the repository `README.md` for the layout and status.

pub mod interfaces;

/// The version reported by this build.
#[must_use]
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
