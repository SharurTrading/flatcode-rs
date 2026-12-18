//! Flatcode is an architecture-first, verification-driven software synthesis
//! engine intended for small local coding models.
//!
//! The domain directories under `src/` are reserved module boundaries. They are
//! not wired into the crate yet; each becomes a module when it grows a typed
//! surface. See the repository `README.md` for the current layout and status.

/// The version reported by this build.
pub fn version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}
