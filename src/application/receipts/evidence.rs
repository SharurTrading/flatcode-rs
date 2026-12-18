use std::{collections::BTreeMap, error::Error, fmt};

use serde::{Deserialize, Serialize};

/// Assurance established by a successful protected check within its scope.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum Assurance {
    /// An empirical check completed with its stated coverage.
    Passed,
    /// A formal model check established the stated bounded proposition.
    BoundedProven,
}

/// Scope of a single required check, independent of its execution outcome.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceScope {
    /// Identifier of the required check.
    pub check: String,
    /// Guarantees covered by the check.
    pub guarantees: Vec<String>,
    /// Assumptions of the guarantee.
    pub assumptions: Vec<String>,
    /// Coverage, bounds and settings.
    pub coverage: String,
    /// Assurance that a successful run would establish.
    pub assurance: Assurance,
}

/// Complete materialized inputs and declared scope of a registry-stage run.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceInput {
    /// Exact package identifier and version.
    pub package: String,
    /// Digest manifest of the protected package.
    pub package_inputs: BTreeMap<String, String>,
    /// All binding roles and requested identifiers.
    pub bindings: BTreeMap<String, String>,
    /// Complete generated source, including protected validation.
    pub source: String,
    /// Digest of the generated source.
    pub source_digest: String,
    /// Execution environment, toolchain, runner and dependency fingerprints.
    pub execution: BTreeMap<String, String>,
    /// Scope of each required check.
    pub checks: Vec<EvidenceScope>,
}

/// Operation that recorded the evidence.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub enum ReceiptOrigin {
    /// Registry release candidate, awaiting independent approval.
    RegistryCandidate,
    /// Consumer-held rerun of protected registry checks.
    ConsumerRerun,
}

/// Evidence returned by a protected run.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub enum ReceiptOutcome {
    /// All required checks completed within their recorded scopes.
    Completed {
        /// Diagnostic report of the checks.
        report: String,
    },
    /// The run did not establish all required checks.
    Blocked {
        /// Failure detail, including individual check verdicts where available.
        detail: String,
    },
}

/// A local registry-stage receipt. Authority is established separately.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Receipt {
    /// Operation responsible for the receipt.
    pub origin: ReceiptOrigin,
    /// Immutable execution input snapshot.
    pub inputs: EvidenceInput,
    /// Recorded outcome of the required checks.
    pub outcome: ReceiptOutcome,
}

/// A release document whose authenticity the trust port has established.
#[derive(Debug)]
pub struct ApprovedRelease {
    /// Immutable registry revision identified by the release authority.
    pub revision: String,
    /// Trusted deterministic evidence producer named in the approval.
    pub producer: String,
    /// Independent acceptance authority named in the approval.
    pub reviewer: String,
    /// Protected approval policy identified by the release.
    pub policy: String,
    /// Digest of the externally approved document.
    pub approval_digest: String,
    /// Exact sealed receipt covered by the approval.
    pub receipt: Receipt,
}

/// A blocked evidence operation.
#[derive(Debug)]
pub enum ReceiptError {
    /// Receipt, package, bindings or execution inputs differ.
    ChangedInputs,
    /// A receipt lacks required completed evidence.
    IncompleteEvidence,
    /// Local evidence was supplied without external authority.
    Untrusted(String),
    /// A materialization, check or persistence operation failed.
    Execution(String),
}

impl fmt::Display for ReceiptError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ChangedInputs => f.write_str("Stale or changed registry evidence inputs"),
            Self::IncompleteEvidence => {
                f.write_str("Blocked: required registry evidence is incomplete")
            }
            Self::Untrusted(detail) => write!(f, "Blocked: untrusted registry receipt: {detail}"),
            Self::Execution(detail) => write!(f, "Blocked: {detail}"),
        }
    }
}

impl Error for ReceiptError {}
