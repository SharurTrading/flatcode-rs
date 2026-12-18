//! Scoped registry evidence and the protected consumer choice.

mod evidence;
mod workflow;

pub use evidence::{
    ApprovedRelease, Assurance, EvidenceInput, EvidenceScope, Receipt, ReceiptError, ReceiptOrigin,
    ReceiptOutcome,
};
pub use workflow::{ReceiptTools, ReceiptTrust, candidate, rerun, reuse};

#[cfg(test)]
mod tests;
