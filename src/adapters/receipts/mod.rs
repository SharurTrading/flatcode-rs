//! Local receipt storage, tool fingerprints and external release verification.

mod attestation;
mod local;
mod profile;
mod seal;

pub use local::LocalReceipts;
pub(super) use profile::{fingerprint, tree_fingerprint};
pub use seal::ReleaseTrust;
pub(super) use seal::{read_catalog, write_catalog};

#[cfg(test)]
mod tests;
