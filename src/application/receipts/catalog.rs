//! Registry checks cover one pinned module and its exact prerequisite closure.
use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{ReceiptError, ReceiptOrigin};
use crate::application::{
    transactions::Build,
    verification::{Execution, Snapshot, check_results},
};

/// Portable registry inputs, including the actual execution profile.
#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogInputs {
    pub(crate) root: String,
    pub(crate) catalog: Snapshot,
    pub(crate) contracts: BTreeMap<String, Contract>,
    pub(crate) files: BTreeMap<String, String>,
    pub(crate) environment: BTreeMap<String, String>,
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Contract {
    pub guarantee: String,
    pub assumption: String,
    pub binding: String,
    pub interface: String,
}

/// A recorded run. Approval is established separately on every read.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogRecord {
    origin: ReceiptOrigin,
    revision: String,
    pub(crate) inputs: CatalogInputs,
    outcome: Outcome,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
enum Outcome {
    Completed { checks: Execution },
    Blocked,
}

/// Authenticated identities and the exact document they both signed.
pub struct CatalogRelease {
    pub(crate) producer: String,
    pub(crate) reviewer: String,
    pub(crate) digest: String,
    pub(crate) record: CatalogRecord,
}

/// Outbound operations for an isolated registry run.
pub trait CatalogTools {
    /// Observe the materialized library, its checks, dependencies and tools.
    ///
    /// # Errors
    /// Rejects missing or unsupported inputs.
    fn observe(&self, build: &Build) -> Result<CatalogInputs, ReceiptError>;

    /// Run all checks without consulting the development cache.
    ///
    /// # Errors
    /// Propagates execution failures.
    fn run(&self, build: &Build) -> Result<Execution, ReceiptError>;

    /// Check each proof against the live obligation and pinned verifier.
    ///
    /// # Errors
    /// Rejects stale or incomplete reports.
    fn check_proofs(&self, results: &Execution) -> Result<(), ReceiptError>;

    /// Read proposed inputs for a local rerun.
    ///
    /// # Errors
    /// Rejects a malformed record or invalid seal.
    fn read(&self, path: &str) -> Result<CatalogRecord, ReceiptError>;

    /// Seal a new immutable record and return its digest.
    ///
    /// # Errors
    /// Rejects occupied destinations and storage failures.
    fn write(&self, path: &str, record: &CatalogRecord) -> Result<String, ReceiptError>;
}

/// Authority established outside the consuming project.
pub trait CatalogTrust {
    /// Authenticate the complete sealed document under both independent roles.
    ///
    /// # Errors
    /// Rejects missing, revoked or invalid approvals.
    fn authenticate(&self, path: &str) -> Result<CatalogRelease, ReceiptError>;
}

fn coverage(
    tools: &impl CatalogTools,
    build: &Build,
    inputs: &CatalogInputs,
    checks: &Execution,
) -> Result<(), ReceiptError> {
    let Build::Library(library) = build else {
        return Err(ReceiptError::ChangedInputs);
    };
    let pins = library.pins().collect();
    let pending = library.composition().pending_review;
    if checks.reused
        || inputs.catalog.modules.len() != library.pins().count()
        || !checks.pending_review.iter().eq(pending.iter())
        || inputs
            .catalog
            .modules
            .values()
            .any(|module| !module.benchmarks.is_empty())
    {
        return Err(ReceiptError::IncompleteEvidence);
    }
    check_results(&pins, &inputs.catalog, checks).map_err(ReceiptError::Execution)?;
    tools.check_proofs(checks)
}

fn valid_revision(revision: &str) -> bool {
    revision.len() == 40
        && revision.bytes().all(|b| b.is_ascii_hexdigit())
        && revision.bytes().any(|b| b != b'0')
}

#[derive(Clone, Copy)]
pub(crate) enum Operation<'a> {
    Candidate { revision: &'a str, out: &'a str },
    Rerun { source: &'a str, out: &'a str },
    Reuse { source: &'a str },
}

pub(crate) fn catalog(
    tools: &impl CatalogTools,
    trust: &impl CatalogTrust,
    build: &Build,
    operation: Operation<'_>,
) -> Result<String, ReceiptError> {
    let (origin, revision, out, inputs) = match operation {
        Operation::Candidate { revision, out } => {
            if !valid_revision(revision) {
                return Err(ReceiptError::Execution(
                    "expected a full registry commit SHA".into(),
                ));
            }
            (
                ReceiptOrigin::RegistryCandidate,
                revision.to_owned(),
                out,
                tools.observe(build)?,
            )
        }
        Operation::Rerun { source, out } => {
            let proposed = tools.read(source)?;
            let current = tools.observe(build)?;
            // Only the local profile can differ. No result or command is imported.
            if proposed.origin != ReceiptOrigin::RegistryCandidate
                || !valid_revision(&proposed.revision)
                || proposed.inputs.root != current.root
                || proposed.inputs.catalog != current.catalog
                || proposed.inputs.contracts != current.contracts
                || proposed.inputs.files != current.files
            {
                return Err(ReceiptError::ChangedInputs);
            }
            (
                ReceiptOrigin::ConsumerRerun,
                proposed.revision,
                out,
                current,
            )
        }
        Operation::Reuse { source } => {
            let release = trust.authenticate(source)?;
            return reuse(tools, build, &release);
        }
    };
    let run = tools.run(build).and_then(|checks| {
        coverage(tools, build, &inputs, &checks)?;
        if tools.observe(build)? != inputs {
            return Err(ReceiptError::ChangedInputs);
        }
        Ok(checks)
    });
    let (outcome, failure) = match run {
        Ok(checks) => (Outcome::Completed { checks }, None),
        Err(error) => (Outcome::Blocked, Some(error)),
    };
    let record = CatalogRecord {
        origin,
        revision,
        inputs,
        outcome,
    };
    let digest = tools.write(out, &record)?;
    if let Some(error) = failure {
        return Err(error);
    }
    summary(&record, &digest, None)
}

fn reuse(
    tools: &impl CatalogTools,
    build: &Build,
    release: &CatalogRelease,
) -> Result<String, ReceiptError> {
    let record = &release.record;
    if release.producer.is_empty()
        || release.reviewer.is_empty()
        || release.producer == release.reviewer
        || !valid_revision(&record.revision)
        || record.origin != ReceiptOrigin::RegistryCandidate
    {
        return Err(ReceiptError::Untrusted(
            "expected an independently reviewed registry run".into(),
        ));
    }
    let Outcome::Completed { checks } = &record.outcome else {
        return Err(ReceiptError::IncompleteEvidence);
    };
    if record.inputs.root != build.pin() || tools.observe(build)? != record.inputs {
        return Err(ReceiptError::ChangedInputs);
    }
    coverage(tools, build, &record.inputs, checks)?;
    summary(record, &release.digest, Some(release))
}

fn summary(
    record: &CatalogRecord,
    digest: &str,
    approval: Option<&CatalogRelease>,
) -> Result<String, ReceiptError> {
    let Outcome::Completed { checks } = &record.outcome else {
        return Err(ReceiptError::IncompleteEvidence);
    };
    let status = match (approval, record.origin) {
        (Some(_), _) => "reused",
        (None, ReceiptOrigin::RegistryCandidate) => "candidate",
        (None, ReceiptOrigin::ConsumerRerun) => "rerun",
    };
    Ok(serde_json::json!({
        "stage":"registry", "status":status, "package":record.inputs.root,
        "revision":record.revision, "sha256":digest,
        "producer":approval.map(|release| &release.producer),
        "reviewer":approval.map(|release| &release.reviewer),
        "modules":checks.tests.len(), "tests_passed":checks.tests.values().map(Vec::len).sum::<usize>(),
        "isolated_proofs":checks.proofs.keys().collect::<Vec<_>>(),
        "pending_review":checks.pending_review,
        "remaining_stages":["instantiation","composition","project"]
    }).to_string())
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use super::*;
    use crate::application::verification::Checks;

    const REVISION: &str = "0123456789abcdef0123456789abcdef01234567";
    const CANDIDATE: Operation<'_> = Operation::Candidate {
        out: "record",
        revision: REVISION,
    };
    const REUSE: Operation<'_> = Operation::Reuse { source: "record" };

    #[derive(Default)]
    struct Registry {
        stored: RefCell<Vec<u8>>,
        environment: Cell<u32>,
        executions: Cell<u32>,
        change_during_run: bool,
    }

    impl CatalogTools for Registry {
        fn observe(&self, build: &Build) -> Result<CatalogInputs, ReceiptError> {
            let Build::Library(library) = build else {
                return Err(ReceiptError::ChangedInputs);
            };
            let mut contracts = BTreeMap::new();
            let mut modules = BTreeMap::new();
            for pin in library.pins() {
                contracts.insert(
                    pin.into(),
                    Contract {
                        guarantee: "ordered records".into(),
                        assumption: "stable IDs".into(),
                        binding: "records".into(),
                        interface: "lookup".into(),
                    },
                );
                modules.insert(
                    pin.into(),
                    Checks {
                        digest: "source".into(),
                        requires: vec![],
                        tests: vec![format!("{pin}.ordering")],
                        proofs: vec![],
                        benchmarks: vec![],
                    },
                );
            }
            Ok(CatalogInputs {
                root: build.pin().into(),
                catalog: Snapshot {
                    context: "policy".into(),
                    modules,
                },
                contracts,
                environment: BTreeMap::from([("tools".into(), self.environment.get().to_string())]),
                files: BTreeMap::from([("records".into(), "content".into())]),
            })
        }

        fn run(&self, build: &Build) -> Result<Execution, ReceiptError> {
            self.executions.set(self.executions.get().saturating_add(1));
            if self.change_during_run {
                self.environment.set(1);
            }
            let inputs = self.observe(build)?;
            Ok(Execution {
                tests: inputs
                    .catalog
                    .modules
                    .into_iter()
                    .map(|(pin, module)| (pin, module.tests))
                    .collect(),
                pending_review: build
                    .composition()
                    .unwrap()
                    .pending_review
                    .into_iter()
                    .collect(),
                ..Execution::default()
            })
        }

        fn check_proofs(&self, checks: &Execution) -> Result<(), ReceiptError> {
            assert!(checks.proofs.is_empty());
            Ok(())
        }

        fn read(&self, _: &str) -> Result<CatalogRecord, ReceiptError> {
            Ok(serde_json::from_slice(&self.stored.borrow()).unwrap())
        }

        fn write(&self, _: &str, record: &CatalogRecord) -> Result<String, ReceiptError> {
            self.stored.replace(serde_json::to_vec(record).unwrap());
            Ok("receipt digest".into())
        }
    }

    impl CatalogTrust for Registry {
        fn authenticate(&self, path: &str) -> Result<CatalogRelease, ReceiptError> {
            Ok(CatalogRelease {
                producer: "producer".into(),
                reviewer: "reviewer".into(),
                record: self.read(path)?,
                digest: "receipt digest".into(),
            })
        }
    }

    #[test]
    fn matching_release_avoids_execution_but_a_rerun_cannot_become_a_release() {
        let tools = Registry::default();
        let build = Build::select("data.cycle_members", &[]).unwrap();
        let request = |operation| catalog(&tools, &tools, &build, operation);
        request(CANDIDATE).unwrap();
        request(REUSE).unwrap();
        assert_eq!(tools.executions.get(), 1);
        tools.environment.set(2);
        assert!(matches!(request(REUSE), Err(ReceiptError::ChangedInputs)));
        request(Operation::Rerun {
            source: "record",
            out: "rerun",
        })
        .unwrap();
        assert_eq!(tools.executions.get(), 2);
        assert!(matches!(request(REUSE), Err(ReceiptError::Untrusted(_))));
    }

    #[test]
    fn input_drift_during_execution_records_a_blocked_attempt() {
        let tools = Registry {
            change_during_run: true,
            ..Registry::default()
        };
        let build = Build::select("backend.bounded_queue", &[]).unwrap();
        assert!(matches!(
            catalog(&tools, &tools, &build, CANDIDATE),
            Err(ReceiptError::ChangedInputs)
        ));
        assert!(matches!(
            tools.read("record").unwrap().outcome,
            Outcome::Blocked
        ));
        assert!(matches!(
            catalog(&tools, &tools, &build, REUSE),
            Err(ReceiptError::IncompleteEvidence)
        ));
    }

    #[test]
    fn approval_cannot_replace_missing_dependency_tests_or_erase_visual_review() {
        let tools = Registry::default();
        let build = Build::select("ui.egui.record_browser", &[]).unwrap();
        catalog(&tools, &tools, &build, CANDIDATE).unwrap();
        let mut release = tools.authenticate("record").unwrap();
        reuse(&tools, &build, &release).unwrap();
        if let Outcome::Completed { checks } = &mut release.record.outcome {
            assert!(
                checks
                    .pending_review
                    .iter()
                    .any(|review| review.contains(build.pin()))
            );
            checks.pending_review.clear();
        }
        assert!(matches!(
            reuse(&tools, &build, &release),
            Err(ReceiptError::IncompleteEvidence)
        ));

        let mut release = tools.authenticate("record").unwrap();
        if let Outcome::Completed { checks } = &mut release.record.outcome {
            assert!(checks.tests.len() > 1);
            checks.tests.retain(|key, _| key == build.pin());
        }
        assert!(reuse(&tools, &build, &release).is_err());
    }
}
