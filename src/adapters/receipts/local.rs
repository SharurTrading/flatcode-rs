use std::collections::BTreeMap;

use crate::adapters::LocalPages;
use crate::application::receipts::{
    Assurance, EvidenceInput, EvidenceScope, Receipt, ReceiptError, ReceiptTools,
};
use crate::application::{Bindings, PageTools, Pages};

use super::{profile, seal};

/// Local implementation of the registry evidence ports using the embedded fixture.
pub struct LocalReceipts;

fn package_inputs() -> BTreeMap<String, String> {
    [
        (
            "specification",
            include_bytes!("../../application/pages.rs").as_slice(),
        ),
        (
            "renderer",
            include_bytes!("../languages/rust/pages.rs").as_slice(),
        ),
        (
            "validator",
            include_bytes!("../verifiers/rust/pages.rs").as_slice(),
        ),
        ("fixture", include_bytes!("../fixture.rs").as_slice()),
        (
            "fixture-pin",
            include_bytes!("../floor_div.sha256").as_slice(),
        ),
        (
            "toolchain",
            include_bytes!("../../../rust-toolchain.toml").as_slice(),
        ),
        (
            "contract-model",
            include_bytes!("../../domain/snippets/contract.rs").as_slice(),
        ),
    ]
    .into_iter()
    .map(|(name, bytes)| (name.to_owned(), seal::digest(bytes)))
    .collect()
}

fn scopes(pages: &Pages<'_>) -> Result<Vec<EvidenceScope>, ReceiptError> {
    let mut scopes = Vec::new();
    for required in pages.contract().checks() {
        let (assurance, coverage) = match required.id() {
            "quotient.proof" => (
                Assurance::BoundedProven,
                "Mathematical integer division on dividend 0..=18446744073709551615 and divisor 1..=18446744073709551615; Z3 UNSAT for counterexample to either quotient bound; solver limit 5 seconds",
            ),
            "quotient.property" => (
                Assurance::Passed,
                "90 positive-divisor input pairs from [0,1,2,5,6,7,12,13,u64::MAX-1,u64::MAX], widening arithmetic, boundary cases and zero rejection; 2 tests, no filtering, no random sampling",
            ),
            "quotient.example" => (
                Assurance::Passed,
                "One executable example with 13/6 and zero rejection; no filtering",
            ),
            _ => return Err(ReceiptError::IncompleteEvidence),
        };
        let assumptions = pages
            .contract()
            .guarantees()
            .iter()
            .filter(|guarantee| required.guarantees().iter().any(|id| id == guarantee.id()))
            .flat_map(|guarantee| guarantee.assumptions().iter().cloned())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        scopes.push(EvidenceScope {
            check: required.id().to_owned(),
            guarantees: required.guarantees().to_vec(),
            assumptions,
            coverage: coverage.to_owned(),
            assurance,
        });
    }
    Ok(scopes)
}

impl ReceiptTools for LocalReceipts {
    fn inputs(&self, pin: &str, bindings: &Bindings) -> Result<EvidenceInput, ReceiptError> {
        let pages = Pages::inspect(pin, &LocalPages).map_err(seal::error)?;
        let source = pages.preview(bindings).map_err(seal::error)?;
        let bound_names = [
            ("function", &bindings.function),
            ("dividend", &bindings.dividend),
            ("divisor", &bindings.divisor),
            ("quotient", &bindings.quotient),
        ]
        .into_iter()
        .map(|(role, name)| (role.to_owned(), name.clone()))
        .collect();
        Ok(EvidenceInput {
            package: Pages::PIN.to_owned(),
            package_inputs: package_inputs(),
            bindings: bound_names,
            source_digest: seal::digest(source.as_bytes()),
            source,
            execution: profile::observe()?,
            checks: scopes(&pages)?,
        })
    }

    fn verify(&self, input: &EvidenceInput, bindings: &Bindings) -> Result<String, ReceiptError> {
        LocalPages
            .verify(&input.source, bindings)
            .map_err(seal::error)
    }

    fn write(&self, destination: &str, receipt: &Receipt) -> Result<(), ReceiptError> {
        seal::write(destination, receipt)
    }

    fn read(&self, path: &str) -> Result<Receipt, ReceiptError> {
        seal::read(path)
    }
}
