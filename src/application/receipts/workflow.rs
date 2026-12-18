use super::{ApprovedRelease, EvidenceInput, Receipt, ReceiptError, ReceiptOrigin, ReceiptOutcome};
use crate::application::Bindings;

/// Port for observing inputs, executing protected checks and storing receipts.
pub trait ReceiptTools {
    /// Independently observe current protected inputs for the requested binding.
    ///
    /// # Errors
    /// Rejects invalid bindings, unavailable tools and changed package inputs.
    fn inputs(&self, pin: &str, bindings: &Bindings) -> Result<EvidenceInput, ReceiptError>;

    /// Execute the embedded checks against the materialized inputs in isolation.
    ///
    /// # Errors
    /// Returns a failure if any required check cannot be established.
    fn verify(&self, input: &EvidenceInput, bindings: &Bindings) -> Result<String, ReceiptError>;

    /// Store a new sealed record.
    ///
    /// # Errors
    /// Returns a failure if the destination exists or storage fails.
    fn write(&self, destination: &str, receipt: &Receipt) -> Result<(), ReceiptError>;

    /// Read a sealed record as untrusted proposed inputs.
    ///
    /// # Errors
    /// Rejects malformed, unsupported or internally inconsistent seals.
    fn read(&self, path: &str) -> Result<Receipt, ReceiptError>;
}

/// Boundary to an externally established release trust root.
pub trait ReceiptTrust {
    /// Authenticate the entire release document and verify its seals.
    ///
    /// # Errors
    /// Rejects absent authority, unknown releases, malformed documents or altered seals.
    fn approve(&self, path: &str) -> Result<ApprovedRelease, ReceiptError>;
}

fn run(
    tools: &impl ReceiptTools,
    pin: &str,
    bindings: &Bindings,
    inputs: EvidenceInput,
    origin: ReceiptOrigin,
    destination: &str,
) -> Result<String, ReceiptError> {
    let outcome = match tools.verify(&inputs, bindings) {
        Ok(report) => match tools.inputs(pin, bindings) {
            Ok(observed) if observed == inputs => ReceiptOutcome::Completed { report },
            Ok(_) => ReceiptOutcome::Blocked {
                detail: "execution inputs changed during verification".to_owned(),
            },
            Err(error) => ReceiptOutcome::Blocked {
                detail: error.to_string(),
            },
        },
        Err(error) => ReceiptOutcome::Blocked {
            detail: error.to_string(),
        },
    };
    let receipt = Receipt {
        origin,
        inputs,
        outcome,
    };
    tools.write(destination, &receipt)?;
    match receipt.outcome {
        ReceiptOutcome::Completed { report } => {
            let operation = match origin {
                ReceiptOrigin::RegistryCandidate => "Registry candidate",
                ReceiptOrigin::ConsumerRerun => "Consumer-held registry-stage rerun",
            };
            Ok(format!(
                "{operation} recorded at {destination}. Local evidence only; independent authority absent.\n{report}"
            ))
        }
        ReceiptOutcome::Blocked { detail } => Err(ReceiptError::Execution(detail)),
    }
}

/// Execute the protected fixture and retain the local release candidate.
///
/// # Errors
/// Propagates input, execution and storage failures.
pub fn candidate(
    tools: &impl ReceiptTools,
    pin: &str,
    bindings: &Bindings,
    destination: &str,
) -> Result<String, ReceiptError> {
    let inputs = tools.inputs(pin, bindings)?;
    run(
        tools,
        pin,
        bindings,
        inputs,
        ReceiptOrigin::RegistryCandidate,
        destination,
    )
}

/// Independently rerun the protected registry checks for a consumer.
///
/// # Errors
/// Rejects a candidate with changed inputs and propagates all run failures.
pub fn rerun(
    tools: &impl ReceiptTools,
    pin: &str,
    bindings: &Bindings,
    candidate_file: &str,
    destination: &str,
) -> Result<String, ReceiptError> {
    let receipt = tools.read(candidate_file)?;
    let current = tools.inputs(pin, bindings)?;
    if receipt.origin != ReceiptOrigin::RegistryCandidate || receipt.inputs != current {
        return Err(ReceiptError::ChangedInputs);
    }
    run(
        tools,
        pin,
        bindings,
        current,
        ReceiptOrigin::ConsumerRerun,
        destination,
    )
}

/// Reuse approved evidence at its original registry scope, after checking freshness.
///
/// # Errors
/// Rejects absent independent trust, changed inputs, incomplete evidence and wrong stage.
pub fn reuse(
    tools: &impl ReceiptTools,
    trust: &impl ReceiptTrust,
    pin: &str,
    bindings: &Bindings,
    release_file: &str,
) -> Result<String, ReceiptError> {
    let release = trust.approve(release_file)?;
    if release.producer.trim().is_empty()
        || release.reviewer.trim().is_empty()
        || release.producer == release.reviewer
        || release.policy.trim().is_empty()
        || release.revision.trim().is_empty()
    {
        return Err(ReceiptError::Untrusted(
            "independent producer and reviewer approval is required".to_owned(),
        ));
    }
    let receipt = release.receipt;
    if receipt.origin != ReceiptOrigin::RegistryCandidate
        || tools.inputs(pin, bindings)? != receipt.inputs
    {
        return Err(ReceiptError::ChangedInputs);
    }
    let ReceiptOutcome::Completed { report } = receipt.outcome else {
        return Err(ReceiptError::IncompleteEvidence);
    };
    Ok(format!(
        "Reused externally approved registry-stage evidence at its original scope.\n\
         Revision: {}\nProducer: {}\nReviewer: {}\nPolicy: {}\nApproval: {}\n\
         Remaining stages: instantiation, composition, project.\n{report}",
        release.revision,
        release.producer,
        release.reviewer,
        release.policy,
        release.approval_digest
    ))
}
