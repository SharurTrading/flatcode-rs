use sha2::{Digest, Sha256};

use super::{languages::rust::render_pages, verifiers::rust::verify_pages};
use crate::application::{Bindings, PageTools, Pages, PilotError};

/// Embedded development fixture. The local pin detects drift, without attesting a release.
pub struct LocalPages;

const PROTECTED: &[&str] = &[
    include_str!("../application/pages.rs"),
    include_str!("languages/rust/pages.rs"),
    include_str!("verifiers/rust/pages.rs"),
];

fn hex_digest(digest: Sha256) -> String {
    digest.finalize().map(|byte| format!("{byte:02x}")).join("")
}

fn check_inputs(inputs: &[&str]) -> Result<(), PilotError> {
    let mut digest = Sha256::new();
    for input in inputs {
        digest.update(Sha256::digest(input.as_bytes()));
    }
    let actual = hex_digest(digest);
    if actual != include_str!("floor_div.sha256").trim() {
        return Err(PilotError::ChangedInputs);
    }
    Ok(())
}

impl PageTools for LocalPages {
    fn check_pin(&self) -> Result<(), PilotError> {
        check_inputs(PROTECTED)
    }

    fn render(&self, bindings: &Bindings) -> Result<String, PilotError> {
        render_pages(bindings).map_err(|error| PilotError::Binding(error.to_string()))
    }

    fn verify(&self, source: &str, bindings: &Bindings) -> Result<String, PilotError> {
        self.check_pin()?;
        let report = verify_pages(source, bindings)
            .map_err(|error| PilotError::Verification(error.to_string()))?;
        let Bindings {
            function,
            dividend,
            divisor,
            quotient,
        } = bindings;
        let package = Pages::PIN;
        let pin = include_str!("floor_div.sha256").trim();
        let source_hash = hex_digest(Sha256::new().chain_update(source.as_bytes()));
        let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
        Ok(format!(
            "Local check only, no reusable certification ({os}, {arch}).\n\
             Package: {package} (fixture SHA-256 {pin})\n\
             Binding: {function}({dividend}, {divisor}) -> {quotient}\n\
             Preview SHA-256: {source_hash}\n{report}"
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changing_any_protected_input_breaks_the_pin() {
        assert!(check_inputs(PROTECTED).is_ok());
        for index in 0..PROTECTED.len() {
            let mut changed = PROTECTED.to_vec();
            changed[index] = "replacement";
            assert!(matches!(
                check_inputs(&changed),
                Err(PilotError::ChangedInputs)
            ));
        }
    }
}
