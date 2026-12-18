use crate::application::receipts::{
    EvidenceInput, Receipt, ReceiptError, ReceiptOrigin, ReceiptOutcome,
};

use super::seal;

pub(super) fn receipt() -> Receipt {
    let source = "complete materialized source".to_owned();
    Receipt {
        origin: ReceiptOrigin::RegistryCandidate,
        inputs: EvidenceInput {
            package: "numeric.floor_div@1.0.0".to_owned(),
            package_inputs: [("specification".to_owned(), "digest".to_owned())].into(),
            bindings: [("function".to_owned(), "bound".to_owned())].into(),
            source_digest: seal::digest(source.as_bytes()),
            source,
            execution: [("profile".to_owned(), "version".to_owned())].into(),
            checks: Vec::new(),
        },
        outcome: ReceiptOutcome::Completed {
            report: "scoped result".to_owned(),
        },
    }
}

#[test]
fn seal_rejects_tampering_and_overwriting() -> Result<(), ReceiptError> {
    let dir = tempfile::tempdir().map_err(seal::error)?;
    let path = dir.path().join("candidate.json");
    let name = path
        .to_str()
        .ok_or_else(|| seal::error("invalid test path"))?;
    let receipt = receipt();
    seal::write(name, &receipt)?;
    assert_eq!(seal::read(name)?, receipt);
    assert!(seal::write(name, &receipt).is_err());
    let contents = std::fs::read_to_string(&path).map_err(seal::error)?;
    std::fs::write(
        &path,
        contents.replace("complete materialized source", "altered source"),
    )
    .map_err(seal::error)?;
    assert!(matches!(seal::read(name), Err(ReceiptError::ChangedInputs)));
    Ok(())
}
