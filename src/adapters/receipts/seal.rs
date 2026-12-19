use std::{fs, io::Write, path::Path};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::application::receipts::{
    ApprovedRelease, CatalogRecord, CatalogRelease, CatalogTrust, Receipt, ReceiptError,
    ReceiptTrust,
};

const CATALOG: &str = "flatcode.catalog-evidence.v1";

const SCHEMA: &str = "flatcode.registry-evidence.v1";

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Seal<R> {
    schema: String,
    stage: String,
    package_input_digest: String,
    receipt_digest: String,
    receipt: R,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    registry_revision: String,
    producer: String,
    reviewer: String,
    policy: String,
    sealed: Seal<Receipt>,
}

pub(super) fn digest(bytes: &[u8]) -> String {
    hex(Sha256::digest(bytes).as_slice())
}

pub(super) fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|byte| {
            let high = usize::from(byte >> 4);
            let low = usize::from(byte & 0x0f);
            [char::from(HEX[high]), char::from(HEX[low])]
        })
        .collect()
}

pub(super) fn error(error: impl std::fmt::Display) -> ReceiptError {
    ReceiptError::Execution(error.to_string())
}

fn canonical_digest(value: &impl Serialize) -> Result<String, ReceiptError> {
    let bytes = serde_json::to_vec(value).map_err(error)?;
    Ok(digest(&bytes))
}

fn check_seal(seal: &Seal<Receipt>) -> Result<(), ReceiptError> {
    if seal.schema != SCHEMA
        || seal.stage != "registry"
        || seal.package_input_digest != canonical_digest(&seal.receipt.inputs)?
        || seal.receipt_digest != canonical_digest(&seal.receipt)?
        || seal.receipt.inputs.source_digest != digest(seal.receipt.inputs.source.as_bytes())
    {
        return Err(ReceiptError::ChangedInputs);
    }
    Ok(())
}

pub(super) fn write(path: &str, receipt: &Receipt) -> Result<(), ReceiptError> {
    write_seal(path, SCHEMA, &receipt.inputs, receipt).map(|_| ())
}

fn write_seal(
    path: &str,
    schema: &str,
    inputs: &impl Serialize,
    receipt: &impl Serialize,
) -> Result<String, ReceiptError> {
    let seal = Seal {
        schema: schema.to_owned(),
        stage: "registry".to_owned(),
        package_input_digest: canonical_digest(inputs)?,
        receipt_digest: canonical_digest(receipt)?,
        receipt,
    };
    let path = Path::new(path);
    let parent = path
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut file = tempfile::NamedTempFile::new_in(parent).map_err(error)?;
    let mut bytes = serde_json::to_vec_pretty(&seal).map_err(error)?;
    bytes.push(b'\n');
    file.write_all(&bytes).map_err(error)?;
    file.as_file().sync_all().map_err(error)?;
    file.persist_noclobber(path).map_err(error)?;
    Ok(digest(&bytes))
}

pub(in crate::adapters) fn write_catalog(
    path: &str,
    record: &CatalogRecord,
) -> Result<String, ReceiptError> {
    write_seal(path, CATALOG, &record.inputs, record)
}

fn decode_catalog(bytes: &[u8]) -> Result<CatalogRecord, ReceiptError> {
    let seal: Seal<CatalogRecord> = serde_json::from_slice(bytes).map_err(error)?;
    if seal.schema != CATALOG
        || seal.stage != "registry"
        || seal.package_input_digest != canonical_digest(&seal.receipt.inputs)?
        || seal.receipt_digest != canonical_digest(&seal.receipt)?
    {
        return Err(ReceiptError::ChangedInputs);
    }
    Ok(seal.receipt)
}

pub(in crate::adapters) fn read_catalog(path: &str) -> Result<CatalogRecord, ReceiptError> {
    decode_catalog(&fs::read(path).map_err(error)?)
}

fn check_withdrawals(digest: &str, list: Option<&str>) -> Result<(), ReceiptError> {
    let mut withdrawn = false;
    for entry in list.into_iter().flat_map(str::split_whitespace) {
        if entry.len() != 64 || !entry.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return Err(ReceiptError::Untrusted(
                "invalid registry withdrawal list".into(),
            ));
        }
        withdrawn |= entry.eq_ignore_ascii_case(digest);
    }
    if withdrawn {
        return Err(ReceiptError::Untrusted("withdrawn registry receipt".into()));
    }
    Ok(())
}

impl CatalogTrust for ReleaseTrust {
    fn authenticate(&self, path: &str) -> Result<CatalogRelease, ReceiptError> {
        let bytes = fs::read(path).map_err(error)?;
        let (producer, reviewer) = super::attestation::verify(path, &bytes)?;
        let digest = digest(&bytes);
        check_withdrawals(&digest, option_env!("FLATCODE_REVOKED_RECEIPTS"))?;
        Ok(CatalogRelease {
            producer,
            reviewer,
            digest,
            record: decode_catalog(&bytes)?,
        })
    }
}

pub(super) fn read(path: &str) -> Result<Receipt, ReceiptError> {
    let seal: Seal<Receipt> =
        serde_json::from_slice(&fs::read(path).map_err(error)?).map_err(error)?;
    check_seal(&seal)?;
    Ok(seal.receipt)
}

/// Verifies one exact release document independently approved outside the writable project.
///
/// The approval digest is supplied only by the trusted build. Builds without an
/// external approval have no authority to reuse recorded evidence.
pub struct ReleaseTrust;

fn open_approved_release(
    bytes: &[u8],
    expected: Option<&str>,
) -> Result<ApprovedRelease, ReceiptError> {
    let digest = digest(bytes);
    if expected != Some(digest.as_str()) {
        return Err(ReceiptError::Untrusted(
            "release does not match the independently approved document".to_owned(),
        ));
    }
    let release: Release = serde_json::from_slice(bytes).map_err(error)?;
    if release.schema != SCHEMA {
        return Err(ReceiptError::Untrusted("unknown release schema".to_owned()));
    }
    check_seal(&release.sealed)?;
    Ok(ApprovedRelease {
        revision: release.registry_revision,
        producer: release.producer,
        reviewer: release.reviewer,
        policy: release.policy,
        approval_digest: digest,
        receipt: release.sealed.receipt,
    })
}

impl ReceiptTrust for ReleaseTrust {
    fn approve(&self, path: &str) -> Result<ApprovedRelease, ReceiptError> {
        let Some(expected) = option_env!("FLATCODE_APPROVED_RELEASE_SHA256") else {
            return Err(ReceiptError::Untrusted(
                "this build has no external release approval".to_owned(),
            ));
        };
        let bytes = fs::read(path).map_err(error)?;
        open_approved_release(&bytes, Some(expected))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn withdrawals_match_whole_digests_regardless_of_case() {
        let receipt = digest(b"receipt");
        let other = digest(b"other");
        for list in [None, Some("  "), Some(other.as_str())] {
            assert!(check_withdrawals(&receipt, list).is_ok());
        }
        let revoked = format!("{other}\n{}\t", receipt.to_ascii_uppercase());
        assert!(matches!(check_withdrawals(&receipt, Some(&revoked)),
            Err(ReceiptError::Untrusted(detail)) if detail.contains("withdrawn")));
    }

    #[test]
    fn one_malformed_withdrawal_blocks_the_entire_policy() {
        let receipt = digest(b"receipt");
        let other = digest(b"other");
        for invalid in [
            format!("{receipt},{other}"),
            receipt[..63].to_owned(),
            format!("sha256:{receipt}"),
            format!("{other} {}", "g".repeat(64)),
            format!("{receipt} malformed"),
        ] {
            assert!(matches!(check_withdrawals(&receipt, Some(&invalid)),
                Err(ReceiptError::Untrusted(detail)) if detail.contains("invalid")));
        }
    }

    #[test]
    fn independently_approved_seal_opens_and_resealing_changes_approval() -> Result<(), ReceiptError>
    {
        let receipt = super::super::tests::receipt();
        let mut release = Release {
            schema: SCHEMA.to_owned(),
            registry_revision: "registry revision".to_owned(),
            producer: "trusted CI".to_owned(),
            reviewer: "independent review".to_owned(),
            policy: "protected policy".to_owned(),
            sealed: Seal {
                schema: SCHEMA.to_owned(),
                stage: "registry".to_owned(),
                package_input_digest: canonical_digest(&receipt.inputs)?,
                receipt_digest: canonical_digest(&receipt)?,
                receipt,
            },
        };
        let bytes = serde_json::to_vec(&release).map_err(error)?;
        let expected = digest(&bytes);
        let approved = open_approved_release(&bytes, Some(&expected))?;
        assert_eq!(approved.receipt, release.sealed.receipt);
        assert_eq!(approved.reviewer, "independent review");
        release.sealed.receipt.outcome = crate::application::receipts::ReceiptOutcome::Completed {
            report: "changed result".to_owned(),
        };
        release.sealed.receipt_digest = canonical_digest(&release.sealed.receipt)?;
        let replaced = serde_json::to_vec(&release).map_err(error)?;
        assert!(matches!(
            open_approved_release(&replaced, Some(&expected)),
            Err(ReceiptError::Untrusted(_))
        ));
        Ok(())
    }

    #[test]
    fn external_approval_must_match_exact_document() {
        let bytes = b"{}";
        assert!(matches!(
            open_approved_release(bytes, None),
            Err(ReceiptError::Untrusted(_))
        ));
        assert!(matches!(
            open_approved_release(bytes, Some("not-the-digest")),
            Err(ReceiptError::Untrusted(_))
        ));
        // An exact digest does not make a malformed release usable.
        assert!(open_approved_release(bytes, Some(&digest(bytes))).is_err());
    }
}
