use std::{
    fs::{self, File},
    path::Path,
    process::{Command, Stdio},
};

use crate::application::receipts::ReceiptError;

const PRODUCER_NAMESPACE: &str = "flatcode-registry-producer-v1";
const REVIEWER_NAMESPACE: &str = "flatcode-registry-reviewer-v1";

fn untrusted(error: impl std::fmt::Display) -> ReceiptError {
    ReceiptError::Untrusted(error.to_string())
}

fn ssh_keygen() -> Command {
    let mut command = Command::new("/usr/bin/ssh-keygen");
    command.env_clear();
    command
}

fn public_key(root: &str) -> Result<String, ReceiptError> {
    let line = root
        .strip_suffix("\r\n")
        .or_else(|| root.strip_suffix('\n'))
        .unwrap_or(root);
    if line
        .chars()
        .any(|character| character.is_control() && character != '\t')
    {
        return Err(untrusted("expected a single ssh-ed25519 public key line"));
    }
    let mut fields = line.split_ascii_whitespace();
    let (Some("ssh-ed25519"), Some(blob)) = (fields.next(), fields.next()) else {
        return Err(untrusted("expected an ssh-ed25519 public key"));
    };
    Ok(format!("ssh-ed25519 {blob}"))
}

fn fingerprint(key: &Path) -> Result<String, ReceiptError> {
    let output = ssh_keygen()
        .args(["-l", "-E", "sha256", "-f"])
        .arg(key)
        .output()
        .map_err(untrusted)?;
    if !output.status.success() {
        return Err(untrusted("invalid ssh-ed25519 public key"));
    }
    let output = std::str::from_utf8(&output.stdout).map_err(untrusted)?;
    let mut fields = output.split_ascii_whitespace();
    match (fields.next(), fields.next()) {
        (Some("256"), Some(fingerprint))
            if fingerprint.starts_with("SHA256:") && output.trim_end().ends_with("(ED25519)") =>
        {
            Ok(fingerprint.to_owned())
        }
        _ => Err(untrusted("invalid ssh-ed25519 public key fingerprint")),
    }
}

fn verify_role(
    path: &str,
    bytes: &[u8],
    role: &str,
    namespace: &str,
    root: &str,
) -> Result<String, ReceiptError> {
    let key = public_key(root)?;
    let directory = tempfile::tempdir_in("/tmp").map_err(untrusted)?;
    let public = directory.path().join("public.key");
    fs::write(&public, format!("{key}\n")).map_err(untrusted)?;
    let fingerprint = fingerprint(&public)?;
    let allowed = directory.path().join("allowed_signers");
    fs::write(&allowed, format!("{role} {key}\n")).map_err(untrusted)?;
    let message = directory.path().join("message");
    fs::write(&message, bytes).map_err(untrusted)?;
    let status = ssh_keygen()
        .args(["-Y", "verify", "-f"])
        .arg(allowed)
        .args(["-I", role, "-n", namespace, "-s"])
        .arg(format!("{path}.{role}.sig"))
        .stdin(File::open(message).map_err(untrusted)?)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(untrusted)?;
    if !status.success() {
        return Err(untrusted(format!(
            "{role} signature did not verify ({status})"
        )));
    }
    Ok(fingerprint)
}

fn verify_with_roots(
    path: &str,
    bytes: &[u8],
    producer: Option<&str>,
    reviewer: Option<&str>,
) -> Result<(String, String), ReceiptError> {
    let (Some(producer), Some(reviewer)) = (producer, reviewer) else {
        return Err(untrusted(
            "this build has no dual registry approval authorities",
        ));
    };
    let producer = verify_role(path, bytes, "producer", PRODUCER_NAMESPACE, producer)?;
    let reviewer = verify_role(path, bytes, "reviewer", REVIEWER_NAMESPACE, reviewer)?;
    if producer == reviewer {
        return Err(untrusted(
            "registry producer and reviewer must use distinct keys",
        ));
    }
    Ok((producer, reviewer))
}

pub(super) fn verify(path: &str, bytes: &[u8]) -> Result<(String, String), ReceiptError> {
    verify_with_roots(
        path,
        bytes,
        option_env!("FLATCODE_REGISTRY_PRODUCER_KEY"),
        option_env!("FLATCODE_REGISTRY_REVIEWER_KEY"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_key(path: &Path) -> Result<String, ReceiptError> {
        let status = ssh_keygen()
            .args(["-q", "-t", "ed25519", "-N", "", "-f"])
            .arg(path)
            .status()
            .map_err(untrusted)?;
        assert!(status.success());
        fs::read_to_string(path.with_extension("pub")).map_err(untrusted)
    }

    fn sign(path: &str, role: &str, namespace: &str, key: &Path) -> Result<(), ReceiptError> {
        let status = ssh_keygen()
            .args(["-Y", "sign", "-f"])
            .arg(key)
            .args(["-n", namespace, path])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(untrusted)?;
        assert!(status.success());
        fs::rename(format!("{path}.sig"), format!("{path}.{role}.sig")).map_err(untrusted)
    }

    #[test]
    fn distinct_role_signatures_cover_exact_bytes() -> Result<(), ReceiptError> {
        let directory = tempfile::tempdir_in("/tmp").map_err(untrusted)?;
        let path = directory.path().join("release.json");
        let path = path
            .to_str()
            .ok_or_else(|| untrusted("invalid test path"))?;
        let bytes = b"{\"evidence\":true}\n";
        fs::write(path, bytes).map_err(untrusted)?;
        let producer_key = directory.path().join("producer");
        let reviewer_key = directory.path().join("reviewer");
        let producer = generate_key(&producer_key)?;
        let reviewer = generate_key(&reviewer_key)?;
        sign(path, "producer", PRODUCER_NAMESPACE, &producer_key)?;
        sign(path, "reviewer", REVIEWER_NAMESPACE, &reviewer_key)?;
        let verify =
            |bytes: &[u8]| verify_with_roots(path, bytes, Some(&producer), Some(&reviewer));
        let (producer_fingerprint, reviewer_fingerprint) = verify(bytes)?;
        assert_eq!(
            producer_fingerprint,
            fingerprint(&producer_key.with_extension("pub"))?
        );
        assert_eq!(
            reviewer_fingerprint,
            fingerprint(&reviewer_key.with_extension("pub"))?
        );
        assert_ne!(producer_fingerprint, reviewer_fingerprint);
        assert!(matches!(
            verify(b"{\"evidence\":true}"),
            Err(ReceiptError::Untrusted(_))
        ));
        assert!(matches!(
            verify_with_roots(path, bytes, Some(&reviewer), Some(&producer)),
            Err(ReceiptError::Untrusted(_))
        ));
        sign(path, "reviewer", PRODUCER_NAMESPACE, &reviewer_key)?;
        assert!(matches!(verify(bytes), Err(ReceiptError::Untrusted(_))));
        fs::write(format!("{path}.reviewer.sig"), b"invalid signature").map_err(untrusted)?;
        assert!(matches!(verify(bytes), Err(ReceiptError::Untrusted(_))));
        fs::remove_file(format!("{path}.reviewer.sig")).map_err(untrusted)?;
        assert!(matches!(verify(bytes), Err(ReceiptError::Untrusted(_))));
        Ok(())
    }

    #[test]
    fn same_signing_key_is_rejected_despite_comments_and_spacing() -> Result<(), ReceiptError> {
        let directory = tempfile::tempdir_in("/tmp").map_err(untrusted)?;
        let path = directory.path().join("release.json");
        let path = path
            .to_str()
            .ok_or_else(|| untrusted("invalid test path"))?;
        let bytes = b"evidence";
        fs::write(path, bytes).map_err(untrusted)?;
        let key = directory.path().join("signer");
        let producer = generate_key(&key)?;
        let reviewer = format!("\t{} reviewer\n", public_key(&producer)?.replace(' ', "\t"));
        sign(path, "producer", PRODUCER_NAMESPACE, &key)?;
        sign(path, "reviewer", REVIEWER_NAMESPACE, &key)?;
        assert!(matches!(
            verify_with_roots(path, bytes, Some(&producer), Some(&reviewer)),
            Err(ReceiptError::Untrusted(detail)) if detail.contains("distinct keys")
        ));
        Ok(())
    }

    #[test]
    fn missing_or_malformed_authority_is_untrusted() -> Result<(), ReceiptError> {
        let directory = tempfile::tempdir_in("/tmp").map_err(untrusted)?;
        let path = directory.path().join("producer");
        let public = generate_key(&path)?;
        assert!(matches!(
            verify_with_roots("release", b"", None, Some(&public)),
            Err(ReceiptError::Untrusted(_))
        ));
        assert!(matches!(
            verify_with_roots("release", b"", Some(&public), None),
            Err(ReceiptError::Untrusted(_))
        ));
        for malformed in [
            "",
            "ssh-rsa AAAA",
            "ssh-ed25519",
            "ssh-ed25519 AAAA\nssh-ed25519 AAAA",
        ] {
            assert!(matches!(
                public_key(malformed),
                Err(ReceiptError::Untrusted(_))
            ));
        }
        assert!(matches!(
            verify_with_roots("release", b"", Some("ssh-ed25519 AAAA"), Some(&public)),
            Err(ReceiptError::Untrusted(detail)) if detail.contains("invalid ssh-ed25519 public key")
        ));
        Ok(())
    }
}
