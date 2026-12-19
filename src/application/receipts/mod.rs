//! Scoped registry evidence and the protected consumer choice.

mod catalog;
mod evidence;
mod workflow;

pub use catalog::{CatalogInputs, CatalogRecord, CatalogRelease, CatalogTools, CatalogTrust};
pub(crate) use catalog::{Contract, Operation, catalog};
pub use evidence::{
    ApprovedRelease, Assurance, EvidenceInput, EvidenceScope, Receipt, ReceiptError, ReceiptOrigin,
    ReceiptOutcome,
};
pub use workflow::{ReceiptTools, ReceiptTrust, candidate, rerun, reuse};

#[cfg(test)]
mod tests;
