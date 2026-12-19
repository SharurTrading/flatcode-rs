use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Catalog inputs at one point in time. A snapshot contains no execution verdicts.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Snapshot {
    /// Common validation setup shared by every module.
    pub context: String,
    /// The exact version of each module and its local obligations.
    pub modules: BTreeMap<String, Checks>,
}

/// Inputs to one module's checks, before propagating changes from prerequisites.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Checks {
    /// Fingerprint of the module's implementation, contract and verification source.
    pub digest: String,
    /// Direct dependencies by exact pin.
    pub requires: Vec<String>,
    /// Declared test cases.
    pub tests: Vec<String>,
    /// Declared formal checks.
    pub proofs: Vec<String>,
    /// Declared performance checks.
    pub benchmarks: Vec<String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Reason {
    New,
    Changed,
    Context,
    Requested,
    Dependency,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Batch {
    pub pin: String,
    pub reason: Reason,
    pub tests: Vec<String>,
    pub proofs: Vec<String>,
    pub benchmarks: Vec<String>,
}

#[derive(Debug, Eq, PartialEq, Serialize)]
pub(crate) struct Plan {
    pub waves: Vec<Vec<Batch>>,
    pub unchanged: Vec<String>,
    pub retired: Vec<String>,
}
