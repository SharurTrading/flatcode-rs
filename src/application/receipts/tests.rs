use std::cell::RefCell;

use super::*;
use crate::application::Bindings;

fn input() -> EvidenceInput {
    EvidenceInput {
        package: "local@1.0.0".to_owned(),
        package_inputs: [("specification".to_owned(), "digest".to_owned())].into(),
        bindings: [("name".to_owned(), "bound".to_owned())].into(),
        source: "complete materialization".to_owned(),
        source_digest: "source digest".to_owned(),
        execution: [("tool".to_owned(), "version".to_owned())].into(),
        checks: vec![EvidenceScope {
            check: "check".to_owned(),
            guarantees: vec!["guarantee".to_owned()],
            assumptions: vec!["assumption".to_owned()],
            coverage: "bounded model".to_owned(),
            assurance: Assurance::BoundedProven,
        }],
    }
}

fn candidate_receipt() -> Receipt {
    Receipt {
        origin: ReceiptOrigin::RegistryCandidate,
        inputs: input(),
        outcome: ReceiptOutcome::Completed {
            report: "scoped result".to_owned(),
        },
    }
}

struct Tools {
    current: EvidenceInput,
    stored: RefCell<Option<Receipt>>,
    run: RefCell<bool>,
    fail: bool,
}

impl Tools {
    fn new() -> Self {
        Self {
            current: input(),
            stored: RefCell::new(None),
            run: RefCell::new(false),
            fail: false,
        }
    }
}

impl ReceiptTools for Tools {
    fn inputs(&self, _pin: &str, _bindings: &Bindings) -> Result<EvidenceInput, ReceiptError> {
        Ok(self.current.clone())
    }
    fn verify(&self, _: &EvidenceInput, _: &Bindings) -> Result<String, ReceiptError> {
        self.run.replace(true);
        if self.fail {
            return Err(ReceiptError::Execution("required check failed".to_owned()));
        }
        Ok("scoped result".to_owned())
    }
    fn write(&self, _: &str, receipt: &Receipt) -> Result<(), ReceiptError> {
        let bytes = serde_json::to_vec(receipt)
            .map_err(|error| ReceiptError::Execution(error.to_string()))?;
        let copy = serde_json::from_slice(&bytes)
            .map_err(|error| ReceiptError::Execution(error.to_string()))?;
        self.stored.replace(Some(copy));
        Ok(())
    }
    fn read(&self, _: &str) -> Result<Receipt, ReceiptError> {
        Ok(candidate_receipt())
    }
}

struct Trust {
    trusted: bool,
    complete: bool,
}

impl ReceiptTrust for Trust {
    fn approve(&self, _: &str) -> Result<ApprovedRelease, ReceiptError> {
        if !self.trusted {
            return Err(ReceiptError::Untrusted("missing approval".to_owned()));
        }
        let mut receipt = candidate_receipt();
        if !self.complete {
            receipt.outcome = ReceiptOutcome::Blocked {
                detail: "failed".to_owned(),
            };
        }
        Ok(ApprovedRelease {
            revision: "independent release revision".to_owned(),
            producer: "external trusted CI".to_owned(),
            reviewer: "independent reviewer".to_owned(),
            policy: "protected policy".to_owned(),
            approval_digest: "external approval digest".to_owned(),
            receipt,
        })
    }
}

#[test]
fn candidate_and_rerun_write_distinct_scoped_receipts() -> Result<(), ReceiptError> {
    let tools = Tools::new();
    candidate(&tools, "local", &Bindings::job_list(), "candidate")?;
    assert_eq!(
        tools.stored.borrow().as_ref().map(|receipt| receipt.origin),
        Some(ReceiptOrigin::RegistryCandidate)
    );
    assert!(*tools.run.borrow());
    tools.run.replace(false);
    let result = rerun(&tools, "local", &Bindings::job_list(), "candidate", "rerun")?;
    assert!(*tools.run.borrow());
    assert_eq!(
        tools.stored.borrow().as_ref().map(|receipt| receipt.origin),
        Some(ReceiptOrigin::ConsumerRerun)
    );
    assert!(result.contains("independent authority absent"));
    Ok(())
}

#[test]
fn changed_inputs_block_both_consumer_routes() {
    let mut tools = Tools::new();
    tools.current.source.push_str("changed");
    let bindings = Bindings::job_list();
    let trust = Trust {
        trusted: true,
        complete: true,
    };
    assert!(matches!(
        rerun(&tools, "local", &bindings, "candidate", "rerun"),
        Err(ReceiptError::ChangedInputs)
    ));
    assert!(matches!(
        reuse(&tools, &trust, "local", &bindings, "release"),
        Err(ReceiptError::ChangedInputs)
    ));
    assert!(!*tools.run.borrow());
}

#[test]
fn reuse_requires_independent_authority_and_completed_evidence() -> Result<(), ReceiptError> {
    let tools = Tools::new();
    let names = Bindings::job_list();
    for (trusted, complete) in [(false, true), (true, false)] {
        assert!(
            reuse(
                &tools,
                &Trust { trusted, complete },
                "local",
                &names,
                "release"
            )
            .is_err()
        );
    }
    let result = reuse(
        &tools,
        &Trust {
            trusted: true,
            complete: true,
        },
        "local",
        &names,
        "release",
    )?;
    assert!(result.contains("Remaining stages: instantiation, composition, project"));
    assert!(!*tools.run.borrow());
    Ok(())
}

#[test]
fn failed_rerun_preserves_failure_without_completed_evidence() {
    let mut tools = Tools::new();
    tools.fail = true;
    assert!(rerun(&tools, "local", &Bindings::job_list(), "candidate", "rerun").is_err());
    assert!(matches!(
        tools
            .stored
            .borrow()
            .as_ref()
            .map(|receipt| &receipt.outcome),
        Some(ReceiptOutcome::Blocked { .. })
    ));
}
